//! Keeps the progress table in README.md in sync with `data/progress/`.

use std::fmt::Write as _;
use std::fs;
use std::time::Duration;

use anyhow::{Context, Result};
use aoc::Day;
use aoc::harness::{format_duration, root_dir};

use crate::progress::Progress;

const START: &str = "<!-- progress:start -->";
const END: &str = "<!-- progress:end -->";

/// Rewrites the table between the progress markers in README.md.
pub fn update() -> Result<()> {
    let path = root_dir().join("README.md");
    let readme = fs::read_to_string(&path).context("Cannot read README.md")?;
    let (Some((before, rest)), true) = (readme.split_once(START), readme.contains(END)) else {
        eprintln!("README.md lacks {START} and {END}; not updating it");
        return Ok(());
    };
    let (_, after) = rest
        .split_once(END)
        .context("progress markers are out of order")?;
    let updated = format!("{before}{START}\n{}{END}{after}", table()?);
    if updated != readme {
        fs::write(&path, updated).context("Cannot write README.md")?;
    }
    Ok(())
}

fn table() -> Result<String> {
    let mut table = String::from("| Day | Puzzle | Stars | Runtime |\n| --: | :-- | :-: | --: |\n");
    let (mut stars, mut total) = (0, Duration::ZERO);
    for day in Day::all() {
        let progress = Progress::load(day)?;
        let title = progress
            .title
            .as_deref()
            .map_or_default(|title| format!("[{title}]({})", day.url()));
        let runtime: Option<Duration> = [&progress.part1, &progress.part2]
            .into_iter()
            .filter_map(|part| part.bench_nanos.map(Duration::from_nanos))
            .reduce(|a, b| a + b);
        stars += progress.stars();
        total += runtime.unwrap_or_default();
        writeln!(
            table,
            "| {} | {title} | {} | {} |",
            day.get(),
            "⭐".repeat(progress.stars()),
            runtime.map_or_default(format_duration),
        )?;
    }
    writeln!(
        table,
        "| | **Total** | **{stars}** | **{}** |",
        format_duration(total)
    )?;
    Ok(table)
}
