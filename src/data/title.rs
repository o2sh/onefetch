use gix::Repository;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Title {
    pub git_username: String,
    pub git_version: String,
}

impl Title {
    pub fn new(repo: &Repository) -> Self {
        Self {
            git_username: get_git_username(repo),
            git_version: get_git_version(),
        }
    }
}

fn get_git_username(repo: &Repository) -> String {
    repo.committer()
        .and_then(Result::ok)
        .map(|c| c.name.to_string())
        .unwrap_or_default()
}

fn get_git_version() -> String {
    let version = std::process::Command::new("git").arg("--version").output();

    match version {
        Ok(v) => git_version_from_output(&v.stdout),
        Err(_) => String::new(),
    }
}

fn git_version_from_output(stdout: &[u8]) -> String {
    String::from_utf8_lossy(stdout)
        .trim_end_matches(['\r', '\n'])
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::git_version_from_output;

    #[test]
    fn removes_lf_and_crlf_line_endings_from_git_version() {
        assert_eq!(
            git_version_from_output(b"git version 2.50.0\n"),
            "git version 2.50.0"
        );
        assert_eq!(
            git_version_from_output(b"git version 2.50.0\r\n"),
            "git version 2.50.0"
        );
    }
}
