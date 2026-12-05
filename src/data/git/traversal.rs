use super::identity::Identity;
use super::metrics::GitMetrics;
use anyhow::Result;
use gix::revision::walk::Sorting;
use gix::traverse::commit::simple::CommitTimeOrder;
use regex::Regex;
use std::collections::HashMap;

pub fn traverse_commit_graph(
    repo: &gix::Repository,
    ignore_author: Option<&Regex>,
    churn_window: usize,
    no_merges: bool,
) -> Result<GitMetrics> {
    let mut number_of_counted_commits = 0;
    let mut time_of_most_recent_commit = None;
    let mut time_of_first_commit = None;
    let mut number_of_commits_by_identity: HashMap<Identity, usize> = HashMap::new();
    let mut commit_times = Vec::new();
    let mut churn_commit_ids = Vec::with_capacity(churn_window);
    let mailmap = repo.open_mailmap();

    let commit_graph = repo.commit_graph().ok();
    let can_use_commit_graph = commit_graph.is_some();

    let commit_iter = repo
        .head_commit()?
        .id()
        .ancestors()
        .sorting(Sorting::ByCommitTime(CommitTimeOrder::NewestFirst))
        .use_commit_graph(can_use_commit_graph)
        .with_commit_graph(commit_graph)
        .all()?;

    for commit in commit_iter {
        let commit = commit?;
        if no_merges && commit.parent_ids.len() > 1 {
            continue;
        }

        let identities = credited_identities(&commit.object()?, &mailmap, ignore_author)?;
        if identities.is_empty() {
            continue;
        }
        for identity in identities {
            *number_of_commits_by_identity.entry(identity).or_default() += 1;
        }

        let commit_time = gix::date::Time::new(
            commit
                .commit_time
                .expect("sorting by time yields this field as part of traversal"),
            0,
        );
        time_of_most_recent_commit.get_or_insert(commit_time);
        time_of_first_commit = Some(commit_time);
        commit_times.push(commit_time.seconds);
        // Churn covers the `churn_window` most recent counted commits, so merges
        // are left out only with `--no-merges`.
        if churn_commit_ids.len() < churn_window {
            churn_commit_ids.push(commit.id);
        }
        number_of_counted_commits += 1;
    }

    let git_metrics = GitMetrics::new(
        number_of_commits_by_identity,
        number_of_counted_commits,
        churn_commit_ids,
        commit_times,
        time_of_first_commit,
        time_of_most_recent_commit,
    );

    Ok(git_metrics)
}

/// The identities a commit counts for: its author and everyone in its
/// `Co-authored-by` trailers, each resolved through the mailmap and credited
/// once. Authors left out by `--ignore-author` are dropped.
fn credited_identities(
    commit: &gix::Commit<'_>,
    mailmap: &gix::mailmap::Snapshot,
    ignore_author: Option<&Regex>,
) -> Result<Vec<Identity>> {
    let author = Identity::resolve(commit.author()?.actor(), mailmap);
    let message = gix::objs::commit::MessageRef::from_bytes(commit.message_raw_sloppy());
    let co_authors = message
        .body()
        .into_iter()
        .flat_map(|body| body.trailers().co_authored_by())
        .filter_map(|trailer| {
            gix::actor::IdentityRef::from_bytes(&trailer.value)
                .ok()
                .map(|co_author| Identity::resolve(co_author, mailmap))
        });

    let mut identities = Vec::new();
    for identity in std::iter::once(author).chain(co_authors) {
        if !identity.is_ignored(ignore_author) && !identities.contains(&identity) {
            identities.push(identity);
        }
    }
    Ok(identities)
}
