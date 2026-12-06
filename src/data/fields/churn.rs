use anyhow::Result;
use gix::bstr::BString;
use gix::diff::Options;
use gix::diff::tree_with_rewrites::Change;
use gix::prelude::ObjectIdExt;
use gix::{Commit, ObjectId, Repository};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileChurn {
    pub file_path: String,
    pub nbr_of_commits: usize,
}

impl FileChurn {
    pub fn new(file_path: String, nbr_of_commits: usize) -> Self {
        Self {
            file_path,
            nbr_of_commits,
        }
    }
}

#[derive(Serialize)]
pub struct Churn {
    pub file_churns: Vec<FileChurn>,
    pub number_of_commits_diffed: usize,
}

impl Churn {
    pub fn new(
        repo: &Repository,
        commit_ids: &[ObjectId],
        number_of_file_churns_to_display: usize,
    ) -> Result<Self> {
        let (number_of_commits_by_file_path, number_of_commits_diffed) =
            compute_churn(repo, commit_ids)?;
        Ok(Self {
            file_churns: compute_file_churns(
                &number_of_commits_by_file_path,
                number_of_file_churns_to_display,
            ),
            number_of_commits_diffed,
        })
    }
}

fn compute_churn(
    repo: &Repository,
    commit_ids: &[ObjectId],
) -> Result<(HashMap<BString, usize>, usize)> {
    let mut number_of_commits_by_file_path = HashMap::new();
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
    repo: &Repository,
) -> Result<bool> {
    let mut parents = commit.parent_ids();
    let parents = (
        match parents.next() {
            Some(parent_id) => match parent_id.try_object()? {
                Some(parent) => parent.into_commit().tree_id()?,
                None => return Ok(false),
            },
            None => gix::hash::ObjectId::empty_tree(repo.object_hash()).attach(repo),
        },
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
        return Ok(true);
    }

    Ok(false)
}

fn compute_file_churns(
    number_of_commits_by_file_path: &HashMap<BString, usize>,
    number_of_file_churns_to_display: usize,
) -> Vec<FileChurn> {
    let mut number_of_commits_by_file_path_sorted = Vec::from_iter(number_of_commits_by_file_path);

    number_of_commits_by_file_path_sorted.sort_by(|(a_path, a_count), (b_path, b_count)| {
        b_count.cmp(a_count).then_with(|| a_path.cmp(b_path))
    });

    number_of_commits_by_file_path_sorted
        .into_iter()
        .map(|(file_path, nbr_of_commits)| FileChurn::new(file_path.to_string(), *nbr_of_commits))
        .take(number_of_file_churns_to_display)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_file_churns() {
        let mut number_of_commits_by_file_path = HashMap::new();
        number_of_commits_by_file_path.insert("path/to/file1.txt".into(), 2);
        number_of_commits_by_file_path.insert("path/to/file2.txt".into(), 5);
        number_of_commits_by_file_path.insert("path/to/file3.txt".into(), 3);
        number_of_commits_by_file_path.insert("path/to/file4.txt".into(), 7);
        number_of_commits_by_file_path.insert("foo/x/y/file.txt".into(), 70);
        number_of_commits_by_file_path.insert("foo/x/file.txt".into(), 10);

        let number_of_file_churns_to_display = 3;
        let actual = compute_file_churns(
            &number_of_commits_by_file_path,
            number_of_file_churns_to_display,
        );
        let expected = vec![
            FileChurn::new(String::from("foo/x/y/file.txt"), 70),
            FileChurn::new(String::from("foo/x/file.txt"), 10),
            FileChurn::new(String::from("path/to/file4.txt"), 7),
        ];
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_compute_file_churns_breaks_ties_by_path() {
        let number_of_commits_by_file_path: HashMap<BString, usize> =
            ["c.rs", "a.rs", "b.rs", "d.rs"]
                .into_iter()
                .map(|path| (path.into(), 4))
                .collect();

        let actual = compute_file_churns(&number_of_commits_by_file_path, 3);
        let expected = vec![
            FileChurn::new(String::from("a.rs"), 4),
            FileChurn::new(String::from("b.rs"), 4),
            FileChurn::new(String::from("c.rs"), 4),
        ];
        assert_eq!(actual, expected);
    }
}
