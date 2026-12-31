use color_eyre::eyre::Result;
use gix::Repository;
use gix::Url;
use gix::url::Scheme;

pub fn get_repo_url(repo: &Repository, hide_token: bool, http_url: bool) -> Result<String> {
    let remote = match repo.find_default_remote(gix::remote::Direction::Fetch) {
        Some(remote) => remote?,
        None => return Ok(String::new()),
    };

    Ok(remote
        .url(gix::remote::Direction::Fetch)
        .map(|url| format_url(url, hide_token, http_url))
        .unwrap_or_default())
}

fn format_url(url: &Url, hide_token: bool, http_url: bool) -> String {
    if http_url && url.scheme == Scheme::Ssh {
        return create_http_url_from_ssh(url);
    }

    if hide_token && matches!(url.scheme, Scheme::Http | Scheme::Https) {
        let mut url = url.clone();
        url.set_user(None);
        url.set_password(None);
        return url.to_string();
    }
    url.to_string()
}

fn create_http_url_from_ssh(url: &Url) -> String {
    let host = url.host().unwrap_or_default();
    let path = String::from_utf8_lossy(&url.path);
    let path = path.trim_start_matches('/');
    format!("https://{host}/{path}")
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "https://username:token@github.com/user/repo",
        true,
        false,
        "https://github.com/user/repo"
    )]
    #[case(
        "https://user:token@gitlab.com/user/repo",
        true,
        false,
        "https://gitlab.com/user/repo"
    )]
    #[case(
        "git@github.com:user/repo.git",
        false,
        true,
        "https://github.com/user/repo.git"
    )]
    #[case(
        "git@gitlab.com:user/repo",
        false,
        true,
        "https://gitlab.com/user/repo"
    )]
    #[case(
        "https://github.com/user/repo",
        true,
        true,
        "https://github.com/user/repo"
    )]
    #[case(
        "ssh://git@gitlab.example.com:2222/group/repo.git",
        false,
        true,
        "https://gitlab.example.com/group/repo.git"
    )]
    #[case(
        "https://username:token@github.com/user/repo",
        false,
        false,
        "https://username:redacted@github.com/user/repo"
    )]
    fn test_format_url(
        #[case] url: &str,
        #[case] hide_token: bool,
        #[case] http_url: bool,
        #[case] expected: &str,
    ) {
        let url = gix::url::parse(url).unwrap();
        assert_eq!(format_url(&url, hide_token, http_url), expected);
    }

    #[rstest]
    #[case("git@github.com:user/repo.git", "https://github.com/user/repo.git")]
    #[case("git@gitlab.com:user/repo", "https://gitlab.com/user/repo")]
    #[case(
        "ssh://git@github.com/user/repo.git",
        "https://github.com/user/repo.git"
    )]
    #[case(
        "ssh://git@gitlab.example.com:2222/group/repo.git",
        "https://gitlab.example.com/group/repo.git"
    )]
    #[case("ssh://github.com/user/repo", "https://github.com/user/repo")]
    fn test_create_http_url_from_ssh(#[case] url: &str, #[case] expected: &str) {
        let url = gix::url::parse(url).unwrap();
        assert_eq!(create_http_url_from_ssh(&url), expected);
    }
}
