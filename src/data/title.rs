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
    repo.config_snapshot()
        .string("user.name")
        .map(|name| name.to_string())
        .unwrap_or_default()
}

fn get_git_version() -> String {
    let version = std::process::Command::new("git").arg("--version").output();

    match version {
        Ok(v) => String::from_utf8_lossy(&v.stdout).trim_end().to_string(),
        Err(_) => String::new(),
    }
}
