use crate::data::manifest::Manifest;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestInfo {
    pub manifest_type: Option<String>,
}

impl ManifestInfo {
    pub fn new(manifest: Option<&Manifest>) -> Self {
        Self {
            manifest_type: manifest.map(|m| m.manifest_type.to_string()),
        }
    }
}
