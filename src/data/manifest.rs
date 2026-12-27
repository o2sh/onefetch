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

pub fn get_manifests<P: AsRef<Path>>(path: P) -> Result<Vec<Manifest>> {
    let manifests = fs::read_dir(path)?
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

    Ok(manifests)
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
    license: Option<NpmLicense>,
    #[serde(default, deserialize_with = "deserialize_null_as_default")]
    dependencies: HashMap<String, serde_json::Value>,
}

/// Deserializes `null` into an empty map.
//
// npm accepts `dependencies` values other than objects in practice (for example
// `"dependencies": null`), and only `npm ls` cares about the exact shape. Treat `null`
// as "no dependencies" instead of failing the whole manifest over a field that is
// otherwise unused here.
fn deserialize_null_as_default<'de, D>(
    deserializer: D,
) -> Result<HashMap<String, serde_json::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value: Option<HashMap<String, serde_json::Value>> =
        serde::Deserialize::deserialize(deserializer)?;
    Ok(value.unwrap_or_default())
}

/// npm historically allowed `license` to be an object such as
/// `{ "type": "MIT", "url": "..." }` (deprecated, but still common in the wild), while
/// current practice is an SPDX expression string. Accept both, mirroring the PEP 621
/// license handling in [`parse_pyproject_manifest`].
#[derive(Deserialize)]
#[serde(untagged)]
enum NpmLicense {
    Spdx(String),
    Legacy { r#type: Option<String> },
}

impl NpmLicense {
    fn map_to_string(self) -> Option<String> {
        match self {
            Self::Spdx(spdx) => Some(spdx),
            Self::Legacy { r#type } => r#type,
        }
    }
}

fn parse_npm_manifest(path: &Path) -> Result<Manifest> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read package.json at '{}'", path.display()))?;

    parse_npm_manifest_content(&content)
        .with_context(|| format!("Failed to parse package.json at '{}'", path.display()))
}

fn parse_npm_manifest_content(content: &str) -> Result<Manifest> {
    let pkg: PackageJson = serde_json::from_str(content)?;

    Ok(Manifest {
        manifest_type: ManifestType::Npm,
        number_of_dependencies: pkg.dependencies.len(),
        name: pkg.name,
        description: pkg.description,
        version: pkg.version,
        license: pkg.license.and_then(NpmLicense::map_to_string),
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

    #[rstest]
    #[case::spdx(r#""license": "MIT""#, Some("MIT"))]
    #[case::legacy_object(
        r#""license": { "type": "MIT", "url": "https://opensource.org/licenses/MIT" }"#,
        Some("MIT")
    )]
    #[case::legacy_object_no_type(r#""license": { "url": "https://example.com" }"#, None)]
    fn parses_npm_license_forms(#[case] license_field: &str, #[case] expected: Option<&str>) {
        let source = format!(r#"{{ "name": "pkg", "version": "1.0.0", {license_field} }}"#);
        let manifest = parse_npm_manifest_content(&source).unwrap();
        assert_eq!(manifest.license.as_deref(), expected);
    }

    #[test]
    fn parses_npm_manifest_with_null_dependencies() {
        let source = r#"{
            "name": "pkg",
            "version": "1.2.3",
            "description": "a package",
            "license": "MIT",
            "dependencies": null
        }"#;
        let manifest = parse_npm_manifest_content(source).unwrap();
        assert_eq!(manifest.number_of_dependencies, 0);
        assert_eq!(manifest.name.as_deref(), Some("pkg"));
        assert_eq!(manifest.version.as_deref(), Some("1.2.3"));
        assert_eq!(manifest.description.as_deref(), Some("a package"));
        assert_eq!(manifest.license.as_deref(), Some("MIT"));
    }

    #[test]
    fn npm_parse_still_fails_on_invalid_json() {
        let error = parse_npm_manifest_content("{ not json").unwrap_err();
        assert!(!error.to_string().is_empty());
    }
}
