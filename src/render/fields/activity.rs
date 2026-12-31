use super::FieldView;
use crate::data::fields::activity::Activity;
use crate::render::RenderOptions;
use crate::render::text::{Line, Segment};

const NO_COMMITS: char = '·';
const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

impl FieldView for Activity {
    fn value(&self, options: &RenderOptions) -> Vec<Line> {
        let commits = match self.total() {
            1 => "1 commit".to_string(),
            n => format!("{} commits", options.number(&n)),
        };
        vec![Line::from(vec![
            Segment::new(sparkline(&self.commits_by_month)),
            Segment::new(format!(" {commits}")),
        ])]
    }

    fn key(&self) -> String {
        match self.commits_by_month.len() {
            12 => "Activity (1y)".into(),
            months => format!("Activity ({months}m)"),
        }
    }
}

/// One bar per month, scaled to the busiest month. Months without commits get a
/// dot instead of a bar.
fn sparkline(counts: &[usize]) -> String {
    let max = counts.iter().copied().max().unwrap_or(0);
    counts
        .iter()
        .map(|&count| {
            if count == 0 {
                return NO_COMMITS;
            }
            let level = (count * BARS.len()).div_ceil(max);
            BARS[level - 1]
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(&[0, 0, 0], "···")]
    #[case(&[0, 1, 4, 8], "·▁▄█")]
    #[case(&[1, 100, 50], "▁█▄")]
    #[case(&[3, 3, 3], "███")]
    fn test_sparkline(#[case] counts: &[usize], #[case] expected: &str) {
        assert_eq!(sparkline(counts), expected);
    }

    #[rstest]
    #[case(vec![0; 12], "Activity (1y)", "············", " 0 commits")]
    #[case(vec![0, 1, 2, 0, 0, 4], "Activity (6m)", "·▂▄··█", " 7 commits")]
    #[case(vec![1, 0, 0], "Activity (3m)", "█··", " 1 commit")]
    fn test_display_activity(
        #[case] commits_by_month: Vec<usize>,
        #[case] key: &str,
        #[case] bars: &str,
        #[case] total: &str,
    ) {
        let activity = Activity { commits_by_month };
        assert_eq!(activity.key(), key);
        assert_eq!(
            activity.value(&RenderOptions::default()),
            vec![Line::from(vec![Segment::new(bars), Segment::new(total),])]
        );
    }
}
