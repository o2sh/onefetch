use super::FieldView;
use crate::data::fields::languages::{LanguageWithPercentage, Languages};
use crate::language::{DEFAULT_CHIP_ICON, Language};
use crate::render::RenderOptions;
use crate::render::colors::ansi_color;
use crate::render::text::{Line, Segment};
use owo_colors::DynColors;

const LANGUAGES_BAR_LENGTH: usize = 26;

const LANGUAGES_PER_LINE: usize = 2;

#[derive(Debug, PartialEq)]
struct LanguageDisplayData {
    language: String,
    percentage: f64,
    color: DynColors,
    chip_icon: char,
}

impl LanguageDisplayData {
    fn label(&self) -> String {
        format!("{} ({:.1} %)", self.language, self.percentage)
    }
}

fn prepare_languages(languages: &Languages, options: &RenderOptions) -> Vec<LanguageDisplayData> {
    let mut display_data: Vec<_> = languages
        .languages_with_percentage
        .iter()
        .enumerate()
        .map(
            |(
                rank,
                &LanguageWithPercentage {
                    language,
                    percentage,
                },
            )| LanguageDisplayData {
                language: language.to_string(),
                percentage,
                color: language_color(language, rank, options.true_color),
                chip_icon: language.chip_icon(options.nerd_fonts),
            },
        )
        .collect();
    if let Some(percentage) = other_percentage(languages) {
        display_data.push(LanguageDisplayData {
            language: "Other".to_string(),
            percentage,
            color: ansi_color(7),
            chip_icon: DEFAULT_CHIP_ICON,
        });
    }
    display_data
}

/// A language's own color with true colors, otherwise red to cyan in turn.
fn language_color(language: Language, rank: usize, true_color: bool) -> DynColors {
    if true_color {
        language.chip_color()
    } else {
        ansi_color(1 + (rank % 6) as u8)
    }
}

/// The share of the languages left out by `--number-of-languages`, if any.
fn other_percentage(languages: &Languages) -> Option<f64> {
    let shown: f64 = languages
        .languages_with_percentage
        .iter()
        .map(|l| l.percentage)
        .sum();
    let other = 100.0 - shown;
    // The tolerance absorbs floating-point error when no language was left out.
    (other > 1e-9).then_some(other)
}

fn build_language_bar(languages: &[LanguageDisplayData]) -> Line {
    let mut widths: Vec<usize> = languages
        .iter()
        .map(|language| {
            (language.percentage / 100. * LANGUAGES_BAR_LENGTH as f64)
                .round()
                .max(1.0) as usize
        })
        .collect();
    // Independent rounding and the one-column minimum can leave the bar a few
    // columns short or long. Correct the difference on the widest segment so
    // the bar always has LANGUAGES_BAR_LENGTH columns.
    let mut difference = LANGUAGES_BAR_LENGTH as isize - widths.iter().sum::<usize>() as isize;
    while difference != 0 {
        let Some(index) = (0..widths.len()).max_by_key(|&i| widths[i]) else {
            break;
        };
        if difference > 0 {
            widths[index] += 1;
            difference -= 1;
        } else if widths[index] > 1 {
            widths[index] -= 1;
            difference += 1;
        } else {
            break;
        }
    }

    languages
        .iter()
        .zip(widths)
        .map(|(language, width)| Segment::new(" ".repeat(width)).background(language.color))
        .collect::<Vec<_>>()
        .into()
}

fn build_legend_line(languages: &[LanguageDisplayData]) -> Line {
    let mut segments = Vec::new();
    for language in languages {
        if !segments.is_empty() {
            segments.push(Segment::new(" "));
        }
        segments.push(Segment::new(language.chip_icon).color(language.color));
        segments.push(Segment::new(" "));
        segments.push(Segment::new(language.label()));
    }
    segments.into()
}

impl FieldView for Languages {
    fn value(&self, options: &RenderOptions) -> Vec<Line> {
        let languages = prepare_languages(self, options);

        let mut lines = vec![build_language_bar(&languages)];
        lines.extend(languages.chunks(LANGUAGES_PER_LINE).map(build_legend_line));
        lines
    }

    fn key(&self) -> String {
        let mut title: String = "Language".into();
        let entries =
            self.languages_with_percentage.len() + usize::from(other_percentage(self).is_some());
        if entries > 1 {
            title.push('s');
        }
        title
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    fn language(language: Language, percentage: f64) -> LanguageWithPercentage {
        LanguageWithPercentage {
            language,
            percentage,
        }
    }

    #[test]
    fn test_display_languages() {
        let languages = Languages {
            languages_with_percentage: vec![language(Language::Go, 100_f64)],
        };
        let red = ansi_color(1);

        assert_eq!(
            languages.value(&RenderOptions::default()),
            vec![
                Line::from(vec![
                    Segment::new(" ".repeat(LANGUAGES_BAR_LENGTH)).background(red)
                ]),
                Line::from(vec![
                    Segment::new(DEFAULT_CHIP_ICON).color(red),
                    Segment::new(" "),
                    Segment::new("Go (100.0 %)"),
                ]),
            ]
        );
    }

    #[test]
    fn test_build_language_bar_is_always_full_length() {
        let go = ansi_color(1);
        let erlang = ansi_color(2);
        let java = ansi_color(3);
        let languages: Vec<LanguageDisplayData> = vec![
            LanguageDisplayData {
                language: "Go".to_string(),
                percentage: 100.0 / 3.0,
                color: go,
                chip_icon: DEFAULT_CHIP_ICON,
            },
            LanguageDisplayData {
                language: "Erlang".to_string(),
                percentage: 100.0 / 3.0,
                color: erlang,
                chip_icon: DEFAULT_CHIP_ICON,
            },
            LanguageDisplayData {
                language: "Java".to_string(),
                percentage: 100.0 / 3.0,
                color: java,
                chip_icon: DEFAULT_CHIP_ICON,
            },
        ];

        assert_eq!(build_language_bar(&languages).width(), LANGUAGES_BAR_LENGTH);
    }

    #[test]
    fn test_build_language_bar_multiple_languages() {
        let rust = ansi_color(1);
        let python = ansi_color(2);
        let languages: Vec<LanguageDisplayData> = vec![
            LanguageDisplayData {
                language: "Rust".to_string(),
                percentage: 60.0,
                color: rust,
                chip_icon: DEFAULT_CHIP_ICON,
            },
            LanguageDisplayData {
                language: "Python".to_string(),
                percentage: 40.0,
                color: python,
                chip_icon: DEFAULT_CHIP_ICON,
            },
        ];
        let result = build_language_bar(&languages);

        let rust_bar_width = (0.6 * LANGUAGES_BAR_LENGTH as f64).round() as usize;
        let python_bar_width = (0.4 * LANGUAGES_BAR_LENGTH as f64).round() as usize;

        let expected_result = Line::from(vec![
            Segment::new(" ".repeat(rust_bar_width)).background(rust),
            Segment::new(" ".repeat(python_bar_width)).background(python),
        ]);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn test_prepare_languages() {
        let languages = Languages {
            languages_with_percentage: vec![
                language(Language::Go, 40_f64),
                language(Language::Erlang, 30_f64),
            ],
        };

        let result = prepare_languages(&languages, &RenderOptions::default());

        let expected_result = vec![
            LanguageDisplayData {
                language: Language::Go.to_string(),
                percentage: 40_f64,
                color: ansi_color(1),
                chip_icon: DEFAULT_CHIP_ICON,
            },
            LanguageDisplayData {
                language: Language::Erlang.to_string(),
                percentage: 30_f64,
                color: ansi_color(2),
                chip_icon: DEFAULT_CHIP_ICON,
            },
            LanguageDisplayData {
                language: "Other".to_string(),
                percentage: 30_f64,
                color: ansi_color(7),
                chip_icon: DEFAULT_CHIP_ICON,
            },
        ];

        assert_eq!(result, expected_result);
    }

    #[rstest]
    #[case(0, false, ansi_color(1))]
    #[case(5, false, ansi_color(6))]
    #[case(6, false, ansi_color(1))]
    #[case(0, true, Language::Go.chip_color())]
    fn test_language_color(
        #[case] rank: usize,
        #[case] true_color: bool,
        #[case] expected: DynColors,
    ) {
        assert_eq!(language_color(Language::Go, rank, true_color), expected);
    }

    #[test]
    fn test_key_counts_other_languages() {
        let languages = Languages {
            languages_with_percentage: vec![language(Language::Go, 60_f64)],
        };
        assert_eq!(languages.key(), "Languages");
    }
}
