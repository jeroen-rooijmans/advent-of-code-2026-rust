//! Builds and runs the puzzle binaries in `src/bin/`.

use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use aoc::Day;
use aoc::harness::{MACHINE_OUTPUT_ENV, Report, root_dir};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Unoptimized `dev` profile.
    Debug,
    /// `release` profile: optimized, with overflow checks.
    Release,
    /// `fast` profile (LTO, no overflow checks), averaging many runs.
    Bench,
}

impl Mode {
    fn profile(self) -> &'static str {
        match self {
            Self::Debug => "dev",
            Self::Release => "release",
            Self::Bench => "fast",
        }
    }
}

/// Compiles all puzzle binaries up front.
pub fn build(mode: Mode) -> Result<()> {
    let status = cargo()
        .args(["build", "--quiet", "--package", "aoc", "--bins"])
        .args(["--profile", mode.profile()])
        .status()?;
    ensure!(status.success(), "Build failed");
    Ok(())
}

/// Runs `day` and returns its reports, passing each to `on_report` as it comes
/// in. Anything else the binary prints is passed through.
pub fn run(day: Day, mode: Mode, mut on_report: impl FnMut(&Report)) -> Result<Vec<Report>> {
    let mut command = cargo();
    command
        .args(["run", "--quiet", "--package", "aoc"])
        .args(["--profile", mode.profile()])
        .args(["--bin", &day.to_string()])
        .env(MACHINE_OUTPUT_ENV, "1")
        .stdout(Stdio::piped());
    if mode == Mode::Bench {
        command.args(["--", "--bench"]);
    }
    let mut child = command.spawn().context("Cannot start cargo")?;

    let stdout = child.stdout.take().expect("stdout is piped");
    let mut reports = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line?;
        if let Some(report) = Report::parse_line(&line) {
            on_report(&report);
            reports.push(report);
        } else {
            println!("{line}");
        }
    }
    let status = child.wait()?;
    ensure!(status.success(), "Day {} failed ({status})", day.get());
    Ok(reports)
}

fn cargo() -> Command {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let mut command = Command::new(cargo);
    command.current_dir(root_dir());
    command
}
