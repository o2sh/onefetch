use color_eyre::eyre::Result;
use gix::Repository;
use gix::diff::index::Change;
use gix::status::Item;
use gix::status::index_worktree::iter::Summary;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    /// Changes between `HEAD` and the index.
    pub staged: FileChanges,
    /// Changes between the index and the working tree, untracked files included.
    pub unstaged: FileChanges,
}

/// The number of files per type of change.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChanges {
    pub modified: usize,
    pub added: usize,
    pub deleted: usize,
    pub renamed: usize,
}

impl Pending {
    pub fn new(repo: &Repository) -> Result<Self> {
        let statuses = repo
            .status(gix::progress::Discard)?
            .dirwalk_options(|options| {
                options.emit_untracked(gix::dir::walk::EmissionMode::Matching)
            })
            .into_iter(Vec::new())?;

        let mut staged = FileChanges::default();
        let mut unstaged = FileChanges::default();
        for item in statuses.map_while(Result::ok) {
            match item {
                Item::TreeIndex(change) => staged.count_staged(&change),
                Item::IndexWorktree(item) => {
                    if let Some(summary) = item.summary() {
                        unstaged.count_unstaged(summary);
                    }
                }
            }
        }
        Ok(Self { staged, unstaged })
    }
}

impl FileChanges {
    fn count_staged(&mut self, change: &Change) {
        match change {
            Change::Modification { .. } => self.modified += 1,
            Change::Addition { .. } | Change::Rewrite { copy: true, .. } => self.added += 1,
            Change::Deletion { .. } => self.deleted += 1,
            Change::Rewrite { copy: false, .. } => self.renamed += 1,
        }
    }

    fn count_unstaged(&mut self, summary: Summary) {
        match summary {
            Summary::Modified | Summary::TypeChange => self.modified += 1,
            Summary::Added | Summary::Copied => self.added += 1,
            Summary::Removed => self.deleted += 1,
            Summary::Renamed => self.renamed += 1,
            Summary::IntentToAdd | Summary::Conflict => {}
        }
    }
}
