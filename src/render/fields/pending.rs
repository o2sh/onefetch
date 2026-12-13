use super::FieldView;
use crate::data::fields::pending::Pending;
use crate::render::RenderOptions;
use crate::render::style::Line;

impl FieldView for Pending {
    fn value(&self, options: &RenderOptions) -> Vec<Line> {
        let mut pending = String::new();
        if self.modified > 0 {
            pending = format!("{}+-", options.number(&self.modified));
        }

        if self.added > 0 {
            pending = format!("{} {}+", pending, options.number(&self.added));
        }

        if self.deleted > 0 {
            pending = format!("{} {}-", pending, options.number(&self.deleted));
        }

        vec![Line::from(pending.trim())]
    }

    fn key(&self) -> String {
        "Pending".into()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_display_pending() {
        let pending = Pending {
            added: 0,
            deleted: 0,
            modified: 4,
        };

        assert_eq!(
            pending.value(&RenderOptions::default()),
            vec![Line::from("4+-")]
        );
    }

    #[test]
    fn test_pending_counts_use_number_separator() {
        use crate::render::format::NumberSeparator;

        let options = RenderOptions {
            number_separator: NumberSeparator::Comma,
            ..RenderOptions::default()
        };
        let pending = Pending {
            added: 1234,
            deleted: 0,
            modified: 0,
        };

        assert_eq!(pending.value(&options), vec![Line::from("1,234+")]);
    }
}
