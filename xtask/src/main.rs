//! Helper commands for this repository. Run `cargo aoc --help` for an overview.

mod api;
mod clock;
mod progress;
mod puzzle;
mod readme;
mod runner;
mod style;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use aoc::Day;
use aoc::harness::{Report, format_duration, root_dir};
use clap::{Parser, Subcommand};

use crate::api::{Client, Hint, Verdict};
use crate::progress::{Check, Part, Progress};
use crate::puzzle::Puzzle;
use crate::runner::Mode;

/// Template for new solutions; `{{header}}`, `{{url}}` and `{{day}}` get filled in.
const TEMPLATE: &str = include_str!("../day.rs.tmpl");

#[derive(Parser)]
#[command(
    bin_name = "cargo aoc",
    about = "Advent of Code 2026 helper. DAY defaults to today's puzzle."
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Wait for a puzzle to unlock, then download it and scaffold its solution.
    Start {
        /// Defaults to the puzzle unlocking within the hour, else today's.
        day: Option<Day>,
        /// Also open the puzzle in the browser.
        #[arg(long)]
        open: bool,
    },
    /// Create src/bin/DD.rs, data/examples/DD.txt and DD.answers. Never overwrites.
    Scaffold { day: Option<Day> },
    /// Download input and puzzle text. Run again after part 1 for part 2.
    Download { day: Option<Day> },
    /// Run a solution and check its answers against known ones.
    Solve {
        day: Option<Day>,
        /// Submit the answer of this part (1 or 2).
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=2))]
        submit: Option<u8>,
        /// Report mean runtimes of an LTO build and record them for the README.
        #[arg(long, conflicts_with = "debug")]
        bench: bool,
        /// Build without optimizations.
        #[arg(long)]
        debug: bool,
    },
    /// Run every solution; with --bench also refresh the README table.
    All {
        /// Report mean runtimes of an LTO build and record them for the README.
        #[arg(long)]
        bench: bool,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Cmd::Start { day, open } => start(day, open),
        Cmd::Scaffold { day } => scaffold(today_or(day)?),
        Cmd::Download { day } => download(&Client::new()?, today_or(day)?),
        Cmd::Solve {
            day,
            submit,
            bench,
            debug,
        } => {
            let mode = match (bench, debug) {
                (true, _) => Mode::Bench,
                (_, true) => Mode::Debug,
                _ => Mode::Release,
            };
            solve(today_or(day)?, submit, mode)
        }
        Cmd::All { bench } => all(bench),
    }
}

fn today_or(day: Option<Day>) -> Result<Day> {
    day.or_else(clock::today)
        .context("No puzzle today; pass a day number")
}

fn start(day: Option<Day>, open: bool) -> Result<()> {
    let day = match day {
        Some(day) => day,
        None => {
            clock::upcoming().context("No puzzle unlocks within the hour; pass a day number")?
        }
    };
    // Check the session before possibly waiting for hours.
    let client = Client::new()?;
    clock::wait_for_unlock(day);
    download(&client, day)?;
    scaffold(day)?;
    if open {
        open_in_browser(&day.url());
    }
    println!(
        "\nSolve in {}, test with `cargo test --bin {day}`, run with `cargo aoc solve {}`.",
        relative(&day.solution_path()),
        day.get(),
    );
    Ok(())
}

fn scaffold(day: Day) -> Result<()> {
    let path = day.solution_path();
    if path.exists() {
        println!("{} already exists", relative(&path));
    } else {
        let title = Progress::load(day)?.title;
        let code = TEMPLATE
            .replace("{{header}}", &header(day, title.as_deref()))
            .replace("{{url}}", &day.url())
            .replace("{{day}}", &day.get().to_string());
        write(&path, &code)?;
        println!("Created {}", relative(&path));
    }

    let per_part = has_per_part_examples(day);
    let example = day.example_path(None);
    if !per_part && !example.exists() {
        write(&example, "")?;
        println!("Created {} (paste the example here)", relative(&example));
    }
    let answers = day.example_answers_path(None);
    if !per_part && !answers.exists() {
        write(&answers, "part1 =\npart2 =\n")?;
        println!(
            "Created {} (fill in the example answers)",
            relative(&answers)
        );
    }
    Ok(())
}

fn download(client: &Client, day: Day) -> Result<()> {
    if let Some(left) = clock::until_unlock(day) {
        bail!(
            "Day {} unlocks in {}",
            day.get(),
            clock::format_countdown(left)
        );
    }

    // Inputs never change, so they are only fetched once.
    let input = day.input_path();
    if !input.exists() {
        write(&input, &client.input(day)?)?;
        println!("Saved input to {}", relative(&input));
    }

    // The puzzle text grows once part 1 is solved, so it is always fetched.
    let puzzle = Puzzle::parse(&client.puzzle(day)?)?;
    let text = format!(
        "# {}\n\n<{}>\n\n{}\n",
        header(day, puzzle.title.as_deref()),
        day.url(),
        puzzle.markdown,
    );
    write(&day.puzzle_path(), &text)?;
    println!("Saved puzzle text to {}", relative(&day.puzzle_path()));

    let example = day.example_path(None);
    let example_missing = !has_per_part_examples(day)
        && fs::read_to_string(&example).map_or(true, |s| s.trim().is_empty());
    if let Some(code) = &puzzle.example
        && example_missing
    {
        write(&example, code)?;
        let note = style::yellow("first code block of the puzzle; check it is the example");
        println!("Saved example to {} ({note})", relative(&example));
    }

    let mut progress = Progress::load(day)?;
    if puzzle.title.is_some() {
        progress.title.clone_from(&puzzle.title);
    }
    for (part, answer) in (1..=2).zip(puzzle.answers) {
        progress.part_mut(part).answer = Some(answer);
    }
    progress.save(day)?;
    add_title_to_solution(day, progress.title.as_deref())?;
    readme::update()
}

fn solve(day: Day, submit: Option<u8>, mode: Mode) -> Result<()> {
    ensure!(
        day.solution_path().exists(),
        "No solution for day {0} yet; run `cargo aoc start {0}`",
        day.get(),
    );
    if !day.input_path().exists() {
        download(&Client::new()?, day)?;
    }

    let mut progress = Progress::load(day)?;
    println!("{}", style::bold(header(day, progress.title.as_deref())));
    let reports = runner::run(day, mode, |report| {
        println!("{}", describe(report, progress.part(report.part)));
    })?;

    if mode == Mode::Bench {
        record_runtimes(&mut progress, &reports);
        progress.save(day)?;
        readme::update()?;
    }

    if let Some(part) = submit {
        let answer = reports
            .iter()
            .find(|report| report.part == part)
            .and_then(|report| report.answer.clone())
            .with_context(|| format!("Part {part} has no answer to submit"))?;
        submit_answer(day, part, &answer, &mut progress)?;
    }
    Ok(())
}

fn submit_answer(day: Day, part: u8, answer: &str, progress: &mut Progress) -> Result<()> {
    match progress.part(part).check(answer) {
        Check::Correct => {
            println!("Part {part} was already accepted");
            return Ok(());
        }
        Check::Wrong(reason) => bail!("Not submitting {answer}: {reason}"),
        Check::Unknown => {}
    }

    let client = Client::new()?;
    println!("Submitting {answer} for part {part}...");
    let verdict = client.submit(day, part, answer)?;
    let known = progress.part_mut(part);
    match &verdict {
        Verdict::Correct => {
            known.answer = Some(answer.to_owned());
            println!("{}", style::green("✔ That's the right answer!"));
        }
        Verdict::Wrong(hint) => {
            let (list, text) = match hint {
                Some(Hint::TooLow) => (&mut known.too_low, "too low"),
                Some(Hint::TooHigh) => (&mut known.too_high, "too high"),
                None => (&mut known.wrong, "wrong"),
            };
            list.push(answer.to_owned());
            println!(
                "{}",
                style::red(format!("✘ That's not the right answer: {text}"))
            );
        }
        Verdict::Wait(message) | Verdict::Other(message) => {
            println!("{}", style::yellow(message));
        }
        Verdict::AlreadySolved => println!("This part was already solved; syncing..."),
    }
    progress.save(day)?;

    match verdict {
        // After part 1 the page gains the text of part 2; after `AlreadySolved` it shows the
        // answer we do not have yet. Both need a fresh copy of the page.
        Verdict::Correct if part == 1 => download(&client, day),
        Verdict::AlreadySolved => download(&client, day),
        // After part 2 the puzzle text is unchanged and the answer is already saved.
        Verdict::Correct => readme::update(),
        _ => Ok(()),
    }
}

fn all(bench: bool) -> Result<()> {
    let mode = if bench { Mode::Bench } else { Mode::Release };
    let days: Vec<Day> = Day::all()
        .filter(|day| day.solution_path().exists())
        .collect();
    if days.is_empty() {
        println!("No solutions yet; run `cargo aoc start`");
        return Ok(());
    }
    runner::build(mode)?;

    let mut total = Duration::ZERO;
    for day in days {
        let mut progress = Progress::load(day)?;
        println!("{}", style::bold(header(day, progress.title.as_deref())));
        if !day.input_path().exists() {
            println!(
                "  {}",
                style::dim(format!("no input; run `cargo aoc download {}`", day.get()))
            );
            continue;
        }
        let reports = runner::run(day, mode, |report| {
            println!("{}", describe(report, progress.part(report.part)));
        });
        let reports = match reports {
            Ok(reports) => reports,
            Err(err) => {
                println!("  {}", style::red(format!("{err:#}")));
                continue;
            }
        };
        total += reports
            .iter()
            .filter(|report| report.answer.is_some())
            .map(|report| report.elapsed)
            .sum::<Duration>();
        if bench {
            record_runtimes(&mut progress, &reports);
            progress.save(day)?;
        }
    }
    println!(
        "{}",
        style::bold(format!("Total: {}", format_duration(total)))
    );
    if bench {
        readme::update()?;
    }
    Ok(())
}

/// One result line: answer, runtime and how it compares to known answers.
fn describe(report: &Report, known: &Part) -> String {
    let Some(answer) = &report.answer else {
        return format!("  Part {}  {}", report.part, style::dim("unsolved"));
    };
    let mut time = format_duration(report.elapsed);
    if report.runs > 1 {
        time = format!("{time} (mean of {})", report.runs);
    }
    let check = match known.check(answer) {
        Check::Correct => style::green("✔"),
        Check::Wrong(reason) => style::red(format!("✘ {reason}")),
        Check::Unknown => style::dim("?"),
    };
    format!(
        "  Part {}  {answer:<20} {}  {check}",
        report.part,
        style::dim(format!("{time:>12}")),
    )
}

fn record_runtimes(progress: &mut Progress, reports: &[Report]) {
    for report in reports {
        let nanos = u64::try_from(report.elapsed.as_nanos()).ok();
        progress.part_mut(report.part).bench_nanos = report.answer.as_ref().and(nanos);
    }
}

/// Whether `day` has its own example for a part (`DD-1.txt` or `DD-2.txt`),
/// in which case the shared `DD.txt` is neither created nor filled in.
fn has_per_part_examples(day: Day) -> bool {
    (1..=2).any(|part| day.example_path(Some(part)).exists())
}

/// `Day 3: Title`, or `Day 3` while the title is unknown.
fn header(day: Day, title: Option<&str>) -> String {
    match title {
        Some(title) => format!("Day {}: {title}", day.get()),
        None => format!("Day {}", day.get()),
    }
}

/// Fills in the title of a solution scaffolded before its puzzle was downloaded.
fn add_title_to_solution(day: Day, title: Option<&str>) -> Result<()> {
    let path = day.solution_path();
    let (Some(_), Ok(code)) = (title, fs::read_to_string(&path)) else {
        return Ok(());
    };
    let untitled = format!("//! # {}\n", header(day, None));
    if let Some(rest) = code.strip_prefix(&untitled) {
        write(&path, &format!("//! # {}\n{rest}", header(day, title)))?;
    }
    Ok(())
}

fn write(path: &Path, contents: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, contents).with_context(|| format!("Cannot write {}", path.display()))
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root_dir())
        .unwrap_or(path)
        .display()
        .to_string()
}

fn open_in_browser(url: &str) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(err) = Command::new(opener).arg(url).status() {
        eprintln!("Cannot open {url}: {err}");
    }
}
