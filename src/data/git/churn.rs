use anyhow::Result;
use gix::bstr::BString;
use gix::diff::Options;
use gix::diff::tree_with_rewrites::Change;
use gix::prelude::ObjectIdExt;
use gix::{Commit, ObjectId};
use std::collections::HashMap;

type NumberOfCommitsByFilepath = HashMap<BString, usize>;
pub(crate) type ChurnPair = (NumberOfCommitsByFilepath, usize);

/// Diffs each commit against its parent and counts the commits that changed
/// each file. Returns those counts and the number of commits diffed: commits
/// whose trees are missing, as in a partial clone, are skipped.
pub(crate) fn compute_churn(repo: &gix::Repository, commit_ids: &[ObjectId]) -> Result<ChurnPair> {
    let mut number_of_commits_by_file_path = NumberOfCommitsByFilepath::new();
    let mut diffs_computed = 0;
    for &commit_id in commit_ids {
        let commit = repo.find_object(commit_id)?.into_commit();
        if compute_diff_with_parent(&mut number_of_commits_by_file_path, &commit, repo)? {
            diffs_computed += 1;
        }
    }
    Ok((number_of_commits_by_file_path, diffs_computed))
}

fn compute_diff_with_parent(
    change_map: &mut HashMap<BString, usize>,
    commit: &Commit,
    repo: &gix::Repository,
) -> Result<bool> {
    let mut parents = commit.parent_ids();
    let parents = (
        parents
            .next()
            .and_then(|parent_id| parent_id.object().ok()?.into_commit().tree_id().ok())
            .unwrap_or_else(|| gix::hash::ObjectId::empty_tree(repo.object_hash()).attach(repo)),
        parents.next(),
    );

    if let (parent_tree_id, None) = parents {
        let Some(old_tree) = parent_tree_id.try_object()?.map(|tree| tree.into_tree()) else {
            return Ok(false);
        };
        let Some(new_tree) = commit.tree_id()?.try_object()?.map(|tree| tree.into_tree()) else {
            return Ok(false);
        };
        let changes =
            repo.diff_tree_to_tree(&old_tree, &new_tree, Options::default().with_rewrites(None))?;
        for change in &changes {
            let is_file_change = match change {
                Change::Addition { entry_mode, .. } | Change::Modification { entry_mode, .. } => {
                    entry_mode.is_blob()
                }
                Change::Deletion { .. } | Change::Rewrite { .. } => false,
            };
            if is_file_change {
                let path = change.location();
                *change_map.entry(path.to_owned()).or_insert(0) += 1;
            }
        }
    }

    Ok(true)
}
