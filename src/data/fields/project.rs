use crate::data::manifest::Manifest;
use color_eyre::eyre::Result;
use gix::{Repository, bstr::ByteSlice};
use serde::Serialize;
use std::ffi::OsStr;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub repo_name: String,
    pub number_of_branches: usize,
    pub number_of_tags: usize,
}

impl Project {
    pub fn new(repo: &Repository, repo_url: &str, manifest: Option<&Manifest>) -> Result<Self> {
        let repo_name = get_repo_name(repo_url, manifest)?;
        let number_of_branches = get_number_of_remote_branches(repo)?;
        let number_of_tags = get_number_of_tags(repo)?;
        Ok(Self {
            repo_name,
            number_of_branches,
            number_of_tags,
        })
    }
}

fn get_repo_name(repo_url: &str, manifest: Option<&Manifest>) -> Result<String> {
    if !repo_url.is_empty() {
        let url = gix::url::parse(repo_url)?;
        let path = gix::path::from_bstr(url.path.as_bstr())?;
        let repo_name = path
            .file_name()
            .map(OsStr::to_string_lossy)
            .unwrap_or_default();
        let repo_name = repo_name.strip_suffix(".git").unwrap_or(repo_name.as_ref());
        if !repo_name.is_empty() {
            return Ok(repo_name.to_owned());
        }
    }

    Ok(manifest.and_then(|m| m.name.clone()).unwrap_or_default())
}

fn get_number_of_tags(repo: &Repository) -> Result<usize> {
    Ok(repo.references()?.tags()?.filter_map(Result::ok).count())
}

fn get_number_of_remote_branches(repo: &Repository) -> Result<usize> {
    Ok(repo
        .references()?
        .remote_branches()?
        .filter_map(Result::ok)
        .filter(|r| r.target().kind() == gix::refs::Kind::Object)
        .count())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::manifest::ManifestType;

    #[test]
    fn test_get_repo_name_strips_only_git_suffix() -> Result<()> {
        assert_eq!(
            get_repo_name("https://github.com/o2sh/onefetch.git", None)?,
            "onefetch"
        );
        assert_eq!(
            get_repo_name("https://github.com/o2sh/foo.bar", None)?,
            "foo.bar"
        );

        Ok(())
    }

    #[test]
    fn test_get_repo_name_when_no_remote() -> Result<()> {
        let repo_name = get_repo_name("", None)?;
        assert!(repo_name.is_empty());

        Ok(())
    }

    #[test]
    fn test_get_repo_name_falls_back_to_manifest_when_no_remote() -> Result<()> {
        let manifest = Manifest {
            manifest_type: ManifestType::Cargo,
            number_of_dependencies: 0,
            name: Some("my-crate".into()),
            description: None,
            version: None,
            license: None,
        };

        assert_eq!(get_repo_name("", Some(&manifest))?, "my-crate");
        assert_eq!(
            get_repo_name("https://github.com/o2sh/onefetch.git", Some(&manifest))?,
            "onefetch"
        );

        let unnamed_manifest = Manifest {
            name: None,
            ..manifest
        };
        assert!(get_repo_name("", Some(&unnamed_manifest))?.is_empty());

        Ok(())
    }
}
