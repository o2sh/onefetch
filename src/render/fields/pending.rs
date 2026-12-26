use super::FieldView;
use crate::data::fields::pending::{FileChanges, Pending};
use crate::render::RenderOptions;
use crate::render::colors::ansi_color;
use crate::render::text::{Line, Segment};
use owo_colors::DynColors;

impl FieldView for Pending {
    /// Same colors as `git status`: green for staged, red for unstaged.
    fn value(&self, options: &RenderOptions) -> Vec<Line> {
        [
            changes_line(&self.staged, "staged", ansi_color(2), options),
            changes_line(&self.unstaged, "unstaged", ansi_color(1), options),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn key(&self) -> String {
        "Pending".into()
    }
}

/// The counts with the letters of `git status --short`, or `None` without changes.
fn changes_line(
    changes: &FileChanges,
    label: &str,
    color: DynColors,
    options: &RenderOptions,
) -> Option<Line> {
    let counts: Vec<String> = [
        (changes.modified, 'M'),
        (changes.added, 'A'),
        (changes.deleted, 'D'),
        (changes.renamed, 'R'),
    ]
    .iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, letter)| format!("{}{letter}", options.number(count)))
    .collect();

    (!counts.is_empty()).then(|| {
        Line::from(vec![
            Segment::new(counts.join(" ")).color(color),
            Segment::new(format!(" ({label})")),
        ])
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::render::format::NumberSeparator;

    fn staged_line(counts: &str) -> Line {
        Line::from(vec![
            Segment::new(counts).color(ansi_color(2)),
            Segment::new(" (staged)"),
        ])
    }

    fn unstaged_line(counts: &str) -> Line {
        Line::from(vec![
            Segment::new(counts).color(ansi_color(1)),
            Segment::new(" (unstaged)"),
        ])
    }

    #[test]
    fn test_display_staged_and_unstaged() {
        let pending = Pending {
            staged: FileChanges {
                modified: 2,
                added: 2,
                deleted: 1,
                renamed: 1,
            },
            unstaged: FileChanges {
                modified: 3,
                added: 1,
                deleted: 1,
                renamed: 0,
            },
        };

        assert_eq!(
            pending.value(&RenderOptions::default()),
            vec![staged_line("2M 2A 1D 1R"), unstaged_line("3M 1A 1D")]
        );
    }

    #[test]
    fn test_display_only_one_side() {
        let changes = || FileChanges {
            modified: 4,
            ..Default::default()
        };
        let staged = Pending {
            staged: changes(),
            unstaged: FileChanges::default(),
        };
        let unstaged = Pending {
            staged: FileChanges::default(),
            unstaged: changes(),
        };

        let options = RenderOptions::default();
        assert_eq!(staged.value(&options), vec![staged_line("4M")]);
        assert_eq!(unstaged.value(&options), vec![unstaged_line("4M")]);
    }

    #[test]
    fn test_display_nothing_without_changes() {
        let pending = Pending {
            staged: FileChanges::default(),
            unstaged: FileChanges::default(),
        };

        assert!(pending.value(&RenderOptions::default()).is_empty());
    }

    #[test]
    fn test_pending_counts_use_number_separator() {
        let options = RenderOptions {
            number_separator: NumberSeparator::Comma,
            ..RenderOptions::default()
        };
        let pending = Pending {
            staged: FileChanges::default(),
            unstaged: FileChanges {
                modified: 1234,
                added: 5678,
                deleted: 9012,
                renamed: 0,
            },
        };

        assert_eq!(
            pending.value(&options),
            vec![unstaged_line("1,234M 5,678A 9,012D")]
        );
    }
}
