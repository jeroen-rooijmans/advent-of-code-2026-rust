use std::fmt;
use std::time::Duration;

/// Marks a machine-readable report line.
const TAG: &str = "@aoc";

/// The outcome of one puzzle part. Binaries print it, `xtask` parses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub part: u8,
    /// `None` while the part is not solved yet.
    pub answer: Option<String>,
    /// Runtime of a single run; the mean when benchmarked.
    pub elapsed: Duration,
    /// Number of runs `elapsed` is the mean of.
    pub runs: u32,
}

impl Report {
    /// Encodes the report as one tab-separated line.
    pub fn to_line(&self) -> String {
        format!(
            "{TAG}\t{}\t{}\t{}\t{}",
            self.part,
            self.elapsed.as_nanos(),
            self.runs,
            self.answer.as_deref().unwrap_or_default(),
        )
    }

    /// Decodes a line written by [`Report::to_line`].
    pub fn parse_line(line: &str) -> Option<Self> {
        let mut fields = line.strip_prefix(TAG)?.strip_prefix('\t')?.splitn(4, '\t');
        let part = fields.next()?.parse().ok()?;
        let nanos = fields.next()?.parse().ok()?;
        let runs = fields.next()?.parse().ok()?;
        let answer = fields.next()?;
        Some(Self {
            part,
            answer: (!answer.is_empty()).then(|| answer.to_owned()),
            elapsed: Duration::from_nanos(nanos),
            runs,
        })
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(answer) = &self.answer else {
            return write!(f, "Part {}: unsolved", self.part);
        };
        write!(
            f,
            "Part {}: {answer} ({}",
            self.part,
            format_duration(self.elapsed)
        )?;
        if self.runs > 1 {
            write!(f, ", mean of {} runs", self.runs)?;
        }
        f.write_str(")")
    }
}

/// Formats a runtime with a unit that fits its size, like `12.3 µs`.
pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs_f64();
    match duration.as_nanos() {
        0..1_000 => format!("{} ns", duration.as_nanos()),
        1_000..1_000_000 => format!("{:.1} µs", secs * 1e6),
        1_000_000..1_000_000_000 => format!("{:.1} ms", secs * 1e3),
        _ => format!("{secs:.2} s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_round_trip() {
        for answer in [None, Some("42".to_owned()), Some("a b\tc".to_owned())] {
            let report = Report {
                part: 2,
                answer,
                elapsed: Duration::from_micros(1234),
                runs: 7,
            };
            assert_eq!(Report::parse_line(&report.to_line()), Some(report));
        }
        assert_eq!(Report::parse_line("Part 1: 42"), None);
    }

    #[test]
    fn durations() {
        assert_eq!(format_duration(Duration::from_nanos(999)), "999 ns");
        assert_eq!(format_duration(Duration::from_micros(1500)), "1.5 ms");
        assert_eq!(format_duration(Duration::from_secs(2)), "2.00 s");
    }
}
