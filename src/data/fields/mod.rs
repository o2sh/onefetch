pub mod activity;
pub mod authors;
pub mod churn;
pub mod commits;
pub mod contributors;
pub mod created;
pub mod dependencies;
pub mod description;
pub mod head;
pub mod languages;
pub mod last_change;
pub mod licenses;
pub mod lines_of_code;
pub mod manifest;
pub mod pending;
pub mod project;
pub mod size;
pub mod unreleased;
pub mod url;
pub mod version;

use self::activity::Activity;
use self::authors::Authors;
use self::churn::Churn;
use self::commits::Commits;
use self::contributors::Contributors;
use self::created::Created;
use self::dependencies::Dependencies;
use self::description::Description;
use self::head::Head;
use self::languages::Languages;
use self::last_change::LastChange;
use self::licenses::Licenses;
use self::lines_of_code::LinesOfCode;
use self::manifest::ManifestInfo;
use self::pending::Pending;
use self::project::Project;
use self::size::Size;
use self::unreleased::Unreleased;
use self::url::Url;
use self::version::Version;
use serde::ser::{Serialize, SerializeMap, Serializer};

/// The fields `--disabled-fields` can turn off.
#[derive(
    Clone,
    Copy,
    clap::ValueEnum,
    Debug,
    Eq,
    PartialEq,
    serde::Deserialize,
    strum::Display,
    strum::EnumIter,
    strum::EnumMessage,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum FieldKind {
    #[strum(message = "Repository name, remote branch and tag counts")]
    Project,
    #[strum(message = "Project description from the manifest")]
    Description,
    #[strum(message = "Current commit hash, branch and remote tracking branch")]
    Head,
    #[strum(message = "Number of modified, added, deleted and renamed files not yet committed")]
    Pending,
    #[strum(message = "Latest tag, or the manifest version if there is no tag")]
    Version,
    #[strum(message = "Number of commits since the latest tag")]
    Unreleased,
    #[strum(message = "Time since the first commit")]
    Created,
    #[strum(message = "Language breakdown by lines of code")]
    Languages,
    #[strum(message = "Type of the detected manifest")]
    Manifest,
    #[strum(message = "Number of dependencies, from the manifest")]
    Dependencies,
    #[strum(message = "Top authors by share of commits, co-authors included")]
    Authors,
    #[strum(message = "Time since the last commit")]
    LastChange,
    #[strum(message = "Commits per month over the last 3, 6 or 12 months")]
    Activity,
    #[strum(message = "Total number of authors, co-authors included")]
    Contributors,
    #[strum(message = "Remote repository URL")]
    Url,
    #[strum(message = "Total number of commits")]
    Commits,
    #[strum(message = "Files changed most in the latest (N) commits")]
    Churn,
    #[strum(message = "Total lines of code")]
    LinesOfCode,
    #[strum(message = "Total size and number of tracked files in the repository")]
    Size,
    #[strum(message = "Detected from license files, or the license from the manifest")]
    Licenses,
}

/// One info line (or block of lines) and its data.
pub enum Field {
    Project(Project),
    Description(Description),
    Head(Head),
    Pending(Pending),
    Version(Version),
    Unreleased(Unreleased),
    Created(Created),
    Languages(Languages),
    Manifest(ManifestInfo),
    Dependencies(Dependencies),
    Authors(Authors),
    LastChange(LastChange),
    Activity(Activity),
    Contributors(Contributors),
    Url(Url),
    Commits(Commits),
    Churn(Churn),
    LinesOfCode(LinesOfCode),
    Size(Size),
    Licenses(Licenses),
}

/// Serializes as a single-entry map, e.g. `{"HeadInfo": {...}}`, which is the
/// JSON/YAML format of `-o`. A derived impl would match it in JSON but write
/// YAML tags (`!HeadInfo`) instead.
impl Serialize for Field {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::Project(f) => map.serialize_entry("ProjectInfo", f)?,
            Self::Description(f) => map.serialize_entry("DescriptionInfo", f)?,
            Self::Head(f) => map.serialize_entry("HeadInfo", f)?,
            Self::Pending(f) => map.serialize_entry("PendingInfo", f)?,
            Self::Version(f) => map.serialize_entry("VersionInfo", f)?,
            Self::Unreleased(f) => map.serialize_entry("UnreleasedInfo", f)?,
            Self::Created(f) => map.serialize_entry("CreatedInfo", f)?,
            Self::Languages(f) => map.serialize_entry("LanguagesInfo", f)?,
            Self::Manifest(f) => map.serialize_entry("ManifestInfo", f)?,
            Self::Dependencies(f) => map.serialize_entry("DependenciesInfo", f)?,
            Self::Authors(f) => map.serialize_entry("AuthorsInfo", f)?,
            Self::LastChange(f) => map.serialize_entry("LastChangeInfo", f)?,
            Self::Activity(f) => map.serialize_entry("ActivityInfo", f)?,
            Self::Contributors(f) => map.serialize_entry("ContributorsInfo", f)?,
            Self::Url(f) => map.serialize_entry("UrlInfo", f)?,
            Self::Commits(f) => map.serialize_entry("CommitsInfo", f)?,
            Self::Churn(f) => map.serialize_entry("ChurnInfo", f)?,
            Self::LinesOfCode(f) => map.serialize_entry("LocInfo", f)?,
            Self::Size(f) => map.serialize_entry("SizeInfo", f)?,
            Self::Licenses(f) => map.serialize_entry("LicensesInfo", f)?,
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_single_entry_map() {
        let fields = vec![Field::Url(Url::new("https://github.com/o2sh/onefetch"))];

        assert_eq!(
            serde_json::to_string(&fields).unwrap(),
            r#"[{"UrlInfo":{"repoUrl":"https://github.com/o2sh/onefetch"}}]"#
        );
        assert_eq!(
            serde_yaml::to_string(&fields).unwrap(),
            "- UrlInfo:\n    repoUrl: https://github.com/o2sh/onefetch\n"
        );
    }
}
