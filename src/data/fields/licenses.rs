use crate::data::manifest::Manifest;
use anyhow::{Result, bail};
use askalono::{Store, TextData};
use serde::Serialize;
use std::path::Path;
use std::{ffi::OsStr, fs};

const LICENSE_FILES: [&str; 3] = ["LICENSE", "LICENCE", "COPYING"];

static CACHE_DATA: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/license.cache.zstd"
));
const MIN_THRESHOLD: f32 = 0.8;

struct Detector {
    store: Store,
}

impl Detector {
    fn new() -> Result<Self> {
        match Store::from_cache(CACHE_DATA) {
            Ok(store) => Ok(Self { store }),
            Err(e) => {
                bail!("Could not initialize the license detector: {}", e)
            }
        }
    }

    fn detect(&self, dir: &Path, manifest: Option<&Manifest>) -> Result<Vec<String>> {
        let license_from_manifest = manifest.and_then(|m| m.license.clone()).unwrap_or_default();
        if license_from_manifest.is_empty() {
            let mut licenses = fs::read_dir(dir)?
                .filter_map(std::result::Result::ok)
                .map(|entry| entry.path())
                .filter(|entry| {
                    entry.is_file()
                        && entry
                            .file_name()
                            .map(OsStr::to_string_lossy)
                            .is_some_and(is_license_file)
                })
                .filter_map(|entry| {
                    let contents = fs::read_to_string(entry).unwrap_or_default();
                    self.analyze(&contents)
                })
                .collect::<Vec<_>>();

            licenses.sort();
            licenses.dedup();
            Ok(licenses)
        } else {
            Ok(vec![license_from_manifest])
        }
    }

    fn analyze(&self, text: &str) -> Option<String> {
        let matched = self.store.analyze(&TextData::from(text));

        if matched.score >= MIN_THRESHOLD {
            Some(self.names(matched.name))
        } else {
            None
        }
    }

    // Askalono groups licenses with identical texts as aliases of one another,
    // such as GPL-3.0-only and GPL-3.0-or-later, which only differ in the
    // headers recommended for source files. The license file alone cannot tell
    // them apart, so report all of them instead of picking an arbitrary one.
    fn names(&self, name: &str) -> String {
        let mut names = vec![name];
        if let Ok(aliases) = self.store.aliases(name) {
            names.extend(aliases.iter().map(String::as_str));
        }
        names.join(" OR ")
    }
}

fn is_license_file<S: AsRef<str>>(file_name: S) -> bool {
    let file_name = file_name.as_ref().as_bytes();
    LICENSE_FILES.iter().any(|name| {
        file_name
            .get(..name.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(name.as_bytes()))
    })
}

#[derive(Serialize)]
pub struct Licenses {
    pub licenses: Vec<String>,
}

impl Licenses {
    pub fn new(repo_path: &Path, manifest: Option<&Manifest>) -> Result<Self> {
        let licenses = Detector::new()?.detect(repo_path, manifest)?;
        Ok(Self { licenses })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::manifest::ManifestType;

    #[test]
    fn test_detect_license() -> Result<()> {
        let detector = Detector::new()?;
        let license = detector.detect(Path::new("."), None)?;
        assert_eq!(license, vec!["MIT"]);
        Ok(())
    }

    #[test]
    fn test_is_license_file() {
        for file_name in &LICENSE_FILES {
            assert!(is_license_file(file_name));
        }
        assert!(!is_license_file("NOT_LICENSE"));
    }

    #[test]
    fn test_is_license_file_ignores_case() {
        for file_name in ["license", "License.md", "license.txt", "Copying", "licence"] {
            assert!(is_license_file(file_name), "{file_name}");
        }
        assert!(!is_license_file("not_license"));
        assert!(!is_license_file("copyright-notice"));
    }

    #[test]
    fn test_detect_license_from_lowercase_file() -> Result<()> {
        let dir = std::env::temp_dir().join("onefetch-lowercase-license");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        fs::copy("LICENSE.md", dir.join("license"))?;
        let licenses = Detector::new()?.detect(&dir, None);
        fs::remove_dir_all(&dir)?;
        assert_eq!(licenses?, vec!["MIT"]);
        Ok(())
    }

    #[test]
    fn test_license_aliases_are_reported() -> Result<()> {
        let detector = Detector::new()?;
        assert_eq!(
            detector.names("GPL-3.0-only"),
            "GPL-3.0-only OR GPL-3.0-or-later"
        );
        assert_eq!(detector.names("MIT"), "MIT");
        Ok(())
    }

    #[test]
    fn should_read_from_manifest_first() -> Result<()> {
        let licenses = Licenses::new(
            Path::new("."),
            Some(&Manifest {
                manifest_type: ManifestType::Cargo,
                name: None,
                description: None,
                number_of_dependencies: 0,
                version: None,
                license: Some("LICENSE".into()),
            }),
        )?;
        assert_eq!(licenses.licenses, vec!["LICENSE"]);
        Ok(())
    }
}
