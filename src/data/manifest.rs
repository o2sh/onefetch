use anyhow::{Context, Result};
use serde::Deserialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use strum::{Display, EnumIter};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Manifest {
    pub manifest_type: ManifestType,
    pub number_of_dependencies: usize,
    pub name: Option<String>,
    pub description: Option<String>,
    pub version: Option<String>,
    pub license: Option<String>,
}

#[derive(Display, Clone, Copy, PartialEq, Eq, Debug, EnumIter)]
pub enum ManifestType {
    Npm,
    Cargo,
    PyProject,
}

impl ManifestType {
    /// Which manifest wins when a repository has several; the lowest comes first.
    fn priority(self) -> u8 {
        match self {
            Self::Cargo => 0,
            Self::Npm => 1,
            Self::PyProject => 2,
        }
    }
}

/// The manifests found in `path`, in priority order.
///
/// The order must not depend on the one `fs::read_dir` happens to return, or the
/// manifest picked for a repository with several would differ between machines.
pub fn get_manifests<P: AsRef<Path>>(path: P) -> Result<Vec<Manifest>> {
    let mut manifests = fs::read_dir(path)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|p| p.is_file())
        .filter_map(|file_path: PathBuf| {
            let file_name = file_path.file_name()?.to_str()?;
            let manifest_type = file_name_to_manifest_type(file_name)?;
            Some((file_path, manifest_type))
        })
        .filter_map(|(file_path, manifest_type)| match manifest_type {
            ManifestType::Cargo => parse_cargo_manifest(&file_path).ok(),
            ManifestType::Npm => parse_npm_manifest(&file_path).ok(),
            ManifestType::PyProject => parse_pyproject_manifest(&file_path).ok(),
        })
        .collect::<Vec<_>>();
    manifests.sort_by_key(|manifest| manifest.manifest_type.priority());

    Ok(manifests)
}

pub(crate) fn get_manifest(repo_path: &Path) -> Result<Option<Manifest>> {
    let manifests = get_manifests(repo_path)?;

    if manifests.is_empty() {
        Ok(None)
    } else {
        Ok(manifests.first().cloned())
    }
}

fn parse_cargo_manifest(path: &Path) -> Result<Manifest> {
    let m = cargo_toml::Manifest::from_path(path)
        .with_context(|| format!("Failed to parse Cargo.toml at '{}'", path.display()))?;
    let package = m.package.context("Not a package (only a workspace)")?;
    let description = package.description().map(Into::into);

    Ok(Manifest {
        manifest_type: ManifestType::Cargo,
        number_of_dependencies: m.dependencies.len(),
        name: Some(package.name.clone()),
        description,
        version: Some(package.version().to_string()),
        license: package.license().map(Into::into),
    })
}

#[derive(Deserialize)]
struct PackageJson {
    name: Option<String>,
    description: Option<String>,
    version: Option<String>,
    license: Option<String>,
    #[serde(default)]
    dependencies: HashMap<String, serde_json::Value>,
}

fn parse_npm_manifest(path: &Path) -> Result<Manifest> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read package.json at '{}'", path.display()))?;

    let pkg: PackageJson = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse package.json at '{}'", path.display()))?;

    Ok(Manifest {
        manifest_type: ManifestType::Npm,
        number_of_dependencies: pkg.dependencies.len(),
        name: pkg.name,
        description: pkg.description,
        version: pkg.version,
        license: pkg.license,
    })
}

/// A PEP 621 `pyproject.toml` `[project]` table.
///
/// Only the fields that map onto [`Manifest`] are deserialized. Tool-specific
/// tables such as `[tool.poetry]` use a different layout and are not handled here.
#[derive(Deserialize)]
struct PyProject {
    project: Option<PyProjectTable>,
}

#[derive(Deserialize)]
struct PyProjectTable {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
    license: Option<PyProjectLicense>,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// PEP 621 allows `license` to be either an SPDX expression string (PEP 639) or
/// a table with a `text` or `file` key.
///
/// - `Spdx` is the PEP 639 form, e.g. `license = "MIT"`.
/// - `Table.text` is the older PEP 621 form, e.g. `license = { text = "MIT" }`.
///   Its value is free-form: it is conventionally an SPDX identifier, but the
///   spec permits any string (for example the full text of a non-standard
///   license). We surface it verbatim and let the caller decide how to render
///   it, rather than trying to validate it as SPDX.
/// - `license = { file = "LICENSE" }` points at a file and carries no
///   identifier, so it deserializes to `text: None` (the `file` key is ignored).
#[derive(Deserialize)]
#[serde(untagged)]
enum PyProjectLicense {
    Spdx(String),
    Table { text: Option<String> },
}

impl PyProjectLicense {
    fn map_to_string(self) -> Option<String> {
        match self {
            Self::Spdx(spdx) => Some(spdx),
            Self::Table { text } => text,
        }
    }
}

fn parse_pyproject_manifest(path: &Path) -> Result<Manifest> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read pyproject.toml at '{}'", path.display()))?;

    let pyproject: PyProject = toml::from_str(&content)
        .with_context(|| format!("Failed to parse pyproject.toml at '{}'", path.display()))?;

    let project: PyProjectTable = pyproject
        .project
        .context("pyproject.toml has no [project] table")?;

    let license = project.license.and_then(PyProjectLicense::map_to_string);

    Ok(Manifest {
        manifest_type: ManifestType::PyProject,
        number_of_dependencies: project.dependencies.len(),
        name: project.name,
        description: project.description,
        version: project.version,
        license,
    })
}

fn file_name_to_manifest_type(filename: &str) -> Option<ManifestType> {
    match filename {
        "Cargo.toml" => Some(ManifestType::Cargo),
        "package.json" => Some(ManifestType::Npm),
        "pyproject.toml" => Some(ManifestType::PyProject),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::pep_639("license = \"MIT\"", Some("MIT"))]
    #[case::pep_621_text("license = { text = \"Apache-2.0\" }", Some("Apache-2.0"))]
    #[case::pep_621_file("license = { file = \"LICENSE\" }", None)]
    fn parses_pep621_license_forms(#[case] source: &str, #[case] expected: Option<&str>) {
        let table: PyProjectTable = toml::from_str(source).unwrap();
        let license = table.license.and_then(PyProjectLicense::map_to_string);
        assert_eq!(license.as_deref(), expected);
    }
}
