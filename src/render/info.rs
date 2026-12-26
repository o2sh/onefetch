use crate::data::Info;
use crate::data::title::Title;
use crate::render::RenderOptions;
use crate::render::colors::{TextColors, ansi_color};
use crate::render::fields::{FieldView, view};
use crate::render::text::{Line, Segment};

pub fn info_lines(info: &Info, options: &RenderOptions) -> Vec<Line> {
    let colors = TextColors::new(options, info.main_language);
    let mut lines = Vec::new();
    if let Some(title) = &info.title {
        lines.extend(title_lines(title, &colors));
    }
    for field in &info.info_fields {
        lines.extend(field_lines(view(field), options, &colors));
    }
    if !options.no_color_blocks {
        lines.push(Line::default());
        lines.push(color_blocks());
    }
    lines
}

fn title_lines(title: &Title, colors: &TextColors) -> Vec<Line> {
    let title = title_line(title, colors);
    if title.is_empty() {
        return Vec::new();
    }
    let underline = Segment::new("-".repeat(title.width())).color(colors.underline);
    vec![title, Line::from(vec![underline])]
}

fn title_line(title: &Title, colors: &TextColors) -> Line {
    let mut segments = Vec::new();
    for part in [&title.git_username, &title.git_version] {
        if part.is_empty() {
            continue;
        }
        if !segments.is_empty() {
            segments.push(Segment::new(" "));
            segments.push(Segment::new("~").color(colors.tilde).bold());
            segments.push(Segment::new(" "));
        }
        segments.push(Segment::new(part).color(colors.title).bold());
    }
    Line::from(segments)
}

fn field_lines(field: &dyn FieldView, options: &RenderOptions, colors: &TextColors) -> Vec<Line> {
    let value = field.value(options);
    if value.iter().all(Line::is_empty) {
        return Vec::new();
    }

    let key = field.key();
    let indent = " ".repeat(key.chars().count() + 2);

    value
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let mut segments = if i == 0 {
                vec![
                    Segment::new(&key).color(colors.key).bold(),
                    Segment::new(":").color(colors.separator).bold(),
                    Segment::new(" "),
                ]
            } else {
                vec![Segment::new(&indent)]
            };
            for mut segment in line.0 {
                // The value color, unless the field set another one.
                segment.color.get_or_insert(colors.value);
                segments.push(segment);
            }
            Line::from(segments)
        })
        .collect()
}

/// The 8 standard terminal colors.
fn color_blocks() -> Line {
    (0..8)
        .map(|index| Segment::new("   ").background(ansi_color(index)))
        .collect::<Vec<_>>()
        .into()
}

#[cfg(test)]
mod test {
    use super::*;

    struct TestField {
        value: Vec<Line>,
    }

    impl FieldView for TestField {
        fn key(&self) -> String {
            "key".into()
        }

        fn value(&self, _options: &RenderOptions) -> Vec<Line> {
            self.value.clone()
        }
    }

    /// Six different colors.
    fn colors() -> TextColors {
        let options = RenderOptions {
            text_colors: vec![1, 2, 3, 4, 5, 6],
            ..Default::default()
        };
        TextColors::new(&options, None)
    }

    fn title(git_username: &str, git_version: &str) -> Title {
        Title {
            git_username: git_username.into(),
            git_version: git_version.into(),
        }
    }

    #[test]
    fn test_field_lines() {
        let colors = colors();
        let field = TestField {
            value: vec![Line::from("one"), Line::from("two")],
        };
        assert_eq!(
            field_lines(&field, &RenderOptions::default(), &colors),
            vec![
                Line::from(vec![
                    Segment::new("key").color(colors.key).bold(),
                    Segment::new(":").color(colors.separator).bold(),
                    Segment::new(" "),
                    Segment::new("one").color(colors.value),
                ]),
                Line::from(vec![
                    Segment::new("     "),
                    Segment::new("two").color(colors.value)
                ]),
            ]
        );
    }

    #[test]
    fn test_field_lines_no_value() {
        let field = TestField { value: vec![] };
        assert!(field_lines(&field, &RenderOptions::default(), &colors()).is_empty());

        let field = TestField {
            value: vec![Line::from("")],
        };
        assert!(field_lines(&field, &RenderOptions::default(), &colors()).is_empty());
    }

    #[test]
    fn test_title_line() {
        let colors = colors();
        let title = title("onefetch-committer-name", "git version 2.37.2");
        assert_eq!(
            title_line(&title, &colors),
            Line::from(vec![
                Segment::new("onefetch-committer-name")
                    .color(colors.title)
                    .bold(),
                Segment::new(" "),
                Segment::new("~").color(colors.tilde).bold(),
                Segment::new(" "),
                Segment::new("git version 2.37.2")
                    .color(colors.title)
                    .bold(),
            ])
        );
    }

    #[test]
    fn test_title_line_without_git_version() {
        let colors = colors();
        let title = title("onefetch-committer-name", "");
        assert_eq!(
            title_line(&title, &colors),
            Line::from(vec![
                Segment::new("onefetch-committer-name")
                    .color(colors.title)
                    .bold()
            ])
        );
    }

    #[test]
    fn test_title_line_unknown() {
        assert!(title_line(&title("", ""), &colors()).is_empty());
    }

    #[test]
    fn test_title_lines() {
        let colors = colors();
        assert_eq!(
            title_lines(&title("user", ""), &colors),
            vec![
                Line::from(vec![Segment::new("user").color(colors.title).bold()]),
                Line::from(vec![Segment::new("----").color(colors.underline)]),
            ]
        );
    }

    #[test]
    fn test_title_lines_wide_characters() {
        let colors = colors();
        assert_eq!(
            title_lines(&title("张三", ""), &colors),
            vec![
                Line::from(vec![Segment::new("张三").color(colors.title).bold()]),
                Line::from(vec![Segment::new("----").color(colors.underline)]),
            ]
        );
    }

    #[test]
    fn test_title_lines_unknown() {
        assert!(title_lines(&title("", ""), &colors()).is_empty());
    }
}
