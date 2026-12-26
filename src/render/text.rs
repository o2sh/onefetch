//! The lines onefetch prints, made of colored text.

use owo_colors::DynColors;
use unicode_width::UnicodeWidthStr;

/// A piece of text, with its color and whether it is bold.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub text: String,
    pub color: Option<DynColors>,
    pub background: Option<DynColors>,
    pub bold: bool,
}

impl Segment {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            background: None,
            bold: false,
        }
    }

    pub fn color(mut self, color: DynColors) -> Self {
        self.color = Some(color);
        self
    }

    pub fn background(mut self, color: DynColors) -> Self {
        self.background = Some(color);
        self
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line(pub Vec<Segment>);

impl Line {
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|segment| segment.text.is_empty())
    }

    pub fn width(&self) -> usize {
        self.0.iter().map(|segment| segment.text.width()).sum()
    }
}

impl From<Vec<Segment>> for Line {
    fn from(segments: Vec<Segment>) -> Self {
        Self(segments)
    }
}

impl From<String> for Line {
    fn from(value: String) -> Self {
        Self(vec![Segment::new(value)])
    }
}

impl From<&str> for Line {
    fn from(value: &str) -> Self {
        Self(vec![Segment::new(value)])
    }
}
