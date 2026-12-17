use super::FieldView;
use crate::data::fields::manifest::ManifestInfo;
use crate::render::RenderOptions;
use crate::render::style::Line;

impl FieldView for ManifestInfo {
    fn value(&self, _options: &RenderOptions) -> Vec<Line> {
        match &self.manifest_type {
            Some(manifest_type) => vec![Line::from(manifest_type.clone())],
            None => Vec::new(),
        }
    }

    fn key(&self) -> String {
        "Manifest".into()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::manifest::{Manifest, ManifestType};

    #[test]
    fn should_display_manifest_type() {
        let manifest = ManifestInfo::new(Some(&Manifest {
            manifest_type: ManifestType::Cargo,
            name: None,
            description: None,
            number_of_dependencies: 21,
            version: None,
            license: None,
        }));

        assert_eq!(
            manifest.value(&RenderOptions::default()),
            vec![Line::from("Cargo")]
        );
    }

    #[test]
    fn should_display_nothing_without_manifest() {
        let manifest = ManifestInfo::new(None);

        assert!(manifest.value(&RenderOptions::default()).is_empty());
    }
}
