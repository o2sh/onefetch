use anyhow::Result;
use gix::Repository;
use gix::diff::index::Change;
use gix::status::index_worktree::iter::Summary;
use gix::status::{Item, tree_index::TrackRenames};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    pub added: usize,
    pub deleted: usize,
    pub modified: usize,
}

/// What happened to a file since the last commit. The order says which change
/// wins when a file has both a staged and an unstaged one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FileChange {
    Modified,
    Deleted,
    Added,
}

impl Pending {
    pub fn new(repo: &Repository) -> Result<Self> {
        let statuses = repo
            .status(gix::progress::Discard)?
            .dirwalk_options(|options| {
                options.emit_untracked(gix::dir::walk::EmissionMode::Matching)
            })
            // A rename counts as a deleted and an added file.
            .tree_index_track_renames(TrackRenames::Disabled)
            .into_iter(Vec::new())?;

        // Staged and unstaged changes are separate items, so count by path.
        let mut change_by_path = HashMap::new();
        for item in statuses.map_while(Result::ok) {
            let Some(change) = file_change(&item) else {
                continue;
            };
            let known = change_by_path
                .entry(item.location().to_owned())
                .or_insert(change);
            *known = change.max(*known);
        }

        let count = |change| change_by_path.values().filter(|c| **c == change).count();
        Ok(Self {
            added: count(FileChange::Added),
            deleted: count(FileChange::Deleted),
            modified: count(FileChange::Modified),
        })
    }
}

fn file_change(item: &Item) -> Option<FileChange> {
    match item {
        Item::TreeIndex(change) => Some(match change {
            Change::Addition { .. } | Change::Rewrite { .. } => FileChange::Added,
            Change::Deletion { .. } => FileChange::Deleted,
            Change::Modification { .. } => FileChange::Modified,
        }),
        Item::IndexWorktree(item) => match item.summary()? {
            Summary::Added | Summary::Copied | Summary::Renamed => Some(FileChange::Added),
            Summary::Removed => Some(FileChange::Deleted),
            Summary::Modified | Summary::TypeChange => Some(FileChange::Modified),
            Summary::IntentToAdd | Summary::Conflict => None,
        },
    }
}
