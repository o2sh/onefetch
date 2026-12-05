use super::identity::Identity;
use gix::ObjectId;
use gix::date::Time;
use std::collections::HashMap;

pub struct GitMetrics {
    pub number_of_commits_by_identity: HashMap<Identity, usize>,
    pub total_number_of_authors: usize,
    pub total_number_of_commits: usize,
    /// The commits churn covers: the most recent counted ones, newest first.
    pub churn_commit_ids: Vec<ObjectId>,
    pub commit_times: Vec<gix::date::SecondsSinceUnixEpoch>,
    pub time_of_most_recent_commit: gix::date::Time,
    pub time_of_first_commit: gix::date::Time,
}

impl GitMetrics {
    pub fn new(
        number_of_commits_by_identity: HashMap<Identity, usize>,
        total_number_of_commits: usize,
        churn_commit_ids: Vec<ObjectId>,
        commit_times: Vec<gix::date::SecondsSinceUnixEpoch>,
        time_of_first_commit: Option<Time>,
        time_of_most_recent_commit: Option<Time>,
    ) -> Self {
        let total_number_of_authors = number_of_commits_by_identity.len();

        // This could happen if a branch pointed to non-commit object, so no traversal actually happens.
        let (time_of_first_commit, time_of_most_recent_commit) = time_of_first_commit
            .zip(time_of_most_recent_commit)
            .unwrap_or_default();

        Self {
            number_of_commits_by_identity,
            total_number_of_authors,
            total_number_of_commits,
            churn_commit_ids,
            commit_times,
            time_of_most_recent_commit,
            time_of_first_commit,
        }
    }
}
