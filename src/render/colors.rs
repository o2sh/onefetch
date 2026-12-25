//! The colors set by `--text-colors`, `--ascii-colors` and the language.

use super::RenderOptions;
use crate::language::Language;
use owo_colors::{AnsiColors, DynColors};

/// The terminal's default text color.
pub const DEFAULT: DynColors = DynColors::Ansi(AnsiColors::Default);

/// The colors of the info lines, in the order of `--text-colors`.
#[derive(Debug, PartialEq)]
pub struct TextColors {
    pub title: DynColors,
    pub tilde: DynColors,
    pub underline: DynColors,
    pub key: DynColors,
    pub separator: DynColors,
    pub value: DynColors,
}

impl TextColors {
    /// The title and the keys default to the first color of the ascii art.
    pub fn new(options: &RenderOptions, main_language: Option<Language>) -> Self {
        let primary = ascii_colors(options, main_language)
            .first()
            .copied()
            .unwrap_or(DEFAULT);
        let color = |index: usize, default| {
            options
                .text_colors
                .get(index)
                .map_or(default, |&number| ansi_color(number))
        };
        Self {
            title: color(0, primary),
            tilde: color(1, DEFAULT),
            underline: color(2, DEFAULT),
            key: color(3, primary),
            separator: color(4, DEFAULT),
            value: color(5, DEFAULT),
        }
    }
}

/// The colors of `--ascii-colors`, completed by those of `--ascii-language`,
/// or else of the main language.
pub fn ascii_colors(options: &RenderOptions, main_language: Option<Language>) -> Vec<DynColors> {
    let language_colors = match options.ascii_language.or(main_language) {
        Some(language) => language.colors(options.true_color),
        None => vec![DynColors::Ansi(AnsiColors::White)],
    };
    let custom = options.ascii_colors.iter().copied().map(ansi_color);
    let missing = language_colors.into_iter().skip(custom.len());
    custom.chain(missing).collect()
}

/// One of the 16 terminal colors, numbered as on the command line.
pub fn ansi_color(number: u8) -> DynColors {
    DynColors::Ansi(match number {
        0 => AnsiColors::Black,
        1 => AnsiColors::Red,
        2 => AnsiColors::Green,
        3 => AnsiColors::Yellow,
        4 => AnsiColors::Blue,
        5 => AnsiColors::Magenta,
        6 => AnsiColors::Cyan,
        7 => AnsiColors::White,
        8 => AnsiColors::BrightBlack,
        9 => AnsiColors::BrightRed,
        10 => AnsiColors::BrightGreen,
        11 => AnsiColors::BrightYellow,
        12 => AnsiColors::BrightBlue,
        13 => AnsiColors::BrightMagenta,
        14 => AnsiColors::BrightCyan,
        15 => AnsiColors::BrightWhite,
        _ => AnsiColors::Default,
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    /// Stands for `DEFAULT` in the expected color numbers.
    const D: u8 = u8::MAX;

    // Rust's first color is red (1).
    #[rstest]
    #[case(&[], [1, D, D, 1, D, D])]
    #[case(&[9, 10, 11], [9, 10, 11, 1, D, D])]
    #[case(&[9, 10, 11, 12, 13, 14], [9, 10, 11, 12, 13, 14])]
    fn test_text_colors(#[case] text_colors: &[u8], #[case] expected: [u8; 6]) {
        let options = RenderOptions {
            text_colors: text_colors.to_vec(),
            ..Default::default()
        };
        let [title, tilde, underline, key, separator, value] = expected.map(ansi_color);
        assert_eq!(
            TextColors::new(&options, Some(Language::Rust)),
            TextColors {
                title,
                tilde,
                underline,
                key,
                separator,
                value
            }
        );
    }

    #[rstest]
    #[case(None, None, &[], &[7])]
    #[case(None, None, &[3, 5, 8], &[3, 5, 8])]
    #[case(None, Some(Language::Python), &[], &[4, 3])]
    #[case(Some(Language::Rust), None, &[], &[1, D])]
    #[case(Some(Language::Rust), Some(Language::Sh), &[], &[2])]
    #[case(Some(Language::Rust), None, &[2, 3], &[2, 3])]
    // The language's colors fill in for the missing custom ones.
    #[case(Some(Language::Go), None, &[0], &[0, D, 3])]
    fn test_ascii_colors(
        #[case] main_language: Option<Language>,
        #[case] ascii_language: Option<Language>,
        #[case] custom: &[u8],
        #[case] expected: &[u8],
    ) {
        let options = RenderOptions {
            ascii_language,
            ascii_colors: custom.to_vec(),
            ..Default::default()
        };
        let expected: Vec<_> = expected.iter().copied().map(ansi_color).collect();
        assert_eq!(ascii_colors(&options, main_language), expected);
    }

    #[test]
    fn test_ascii_colors_true_color() {
        let options = RenderOptions {
            true_color: true,
            ..Default::default()
        };
        assert_eq!(
            ascii_colors(&options, Some(Language::Rust)),
            [DynColors::Rgb(228, 55, 23), DynColors::Rgb(255, 255, 255)]
        );
    }
}
