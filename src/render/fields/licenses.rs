use super::FieldView;
use crate::data::fields::licenses::Licenses;
use crate::render::RenderOptions;
use crate::render::style::Line;

impl FieldView for Licenses {
    fn value(&self, _options: &RenderOptions) -> Vec<Line> {
        vec![Line::from(self.licenses.join(", "))]
    }

    fn key(&self) -> String {
        let mut title: String = "License".into();
        if self.licenses.len() > 1 {
            title.push('s');
        }
        title
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_display_licenses() {
        let licenses = Licenses {
            licenses: vec!["MIT".into()],
        };
        assert_eq!(
            licenses.value(&RenderOptions::default()),
            vec![Line::from("MIT")]
        );
        assert_eq!(licenses.key(), "License");

        let licenses = Licenses {
            licenses: vec!["Apache-2.0".into(), "MIT".into()],
        };
        assert_eq!(
            licenses.value(&RenderOptions::default()),
            vec![Line::from("Apache-2.0, MIT")]
        );
        assert_eq!(licenses.key(), "Licenses");

        let licenses = Licenses { licenses: vec![] };
        assert_eq!(
            licenses.value(&RenderOptions::default()),
            vec![Line::from("")]
        );
    }
}
