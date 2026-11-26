//! Talks to adventofcode.com, following its automation guidelines: requests
//! carry an identifying User-Agent, inputs are fetched once, and nothing is
//! requested without a command asking for it.

use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs};

use anyhow::{Context, Result, bail};
use aoc::Day;
use ureq::Agent;
use ureq::http::Response;

use crate::puzzle;

const USER_AGENT: &str = "github.com/jeroen-rooijmans/advent-of-code-2026-rust (cargo aoc)";
const SESSION_ENV: &str = "AOC_SESSION";
/// Same location as the `aoc-cli` tool, so one cookie serves both.
const SESSION_FILE: &str = ".adventofcode.session";

pub struct Client {
    agent: Agent,
    cookie: String,
}

/// What adventofcode.com said about a submitted answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Correct,
    Wrong(Option<Hint>),
    /// Submitted too soon after a wrong answer; holds the server's message.
    Wait(String),
    AlreadySolved,
    Other(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Hint {
    TooLow,
    TooHigh,
}

impl Client {
    pub fn new() -> Result<Self> {
        let agent = Agent::config_builder()
            .user_agent(USER_AGENT)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        Ok(Self {
            agent,
            cookie: format!("session={}", session()?),
        })
    }

    pub fn input(&self, day: Day) -> Result<String> {
        let url = format!("{}/input", day.url());
        let response = self.agent.get(&url).header("Cookie", &self.cookie).call();
        read_body(&url, response?)
    }

    pub fn puzzle(&self, day: Day) -> Result<String> {
        let url = day.url();
        let response = self.agent.get(&url).header("Cookie", &self.cookie).call();
        read_body(&url, response?)
    }

    pub fn submit(&self, day: Day, part: u8, answer: &str) -> Result<Verdict> {
        let url = format!("{}/answer", day.url());
        let response = self
            .agent
            .post(&url)
            .header("Cookie", &self.cookie)
            .send_form([("level", part.to_string().as_str()), ("answer", answer)]);
        Ok(Verdict::parse(&read_body(&url, response?)?))
    }
}

impl Verdict {
    fn parse(html: &str) -> Self {
        let message = puzzle::message(html);
        if message.contains("That's the right answer") {
            Self::Correct
        } else if message.contains("not the right answer") {
            Self::Wrong(if message.contains("too low") {
                Some(Hint::TooLow)
            } else if message.contains("too high") {
                Some(Hint::TooHigh)
            } else {
                None
            })
        } else if message.contains("answer too recently") {
            Self::Wait(message)
        } else if message.contains("Did you already complete it?") {
            Self::AlreadySolved
        } else {
            Self::Other(message)
        }
    }
}

fn read_body(url: &str, mut response: Response<ureq::Body>) -> Result<String> {
    let status = response.status();
    let body = response
        .body_mut()
        .read_to_string()
        .with_context(|| format!("Cannot read response of {url}"))?;
    match status.as_u16() {
        200 => Ok(body),
        400 | 500 => bail!(
            "{url}: {status}; is the session cookie still valid?\n{}",
            body.trim()
        ),
        404 => bail!("{url}: {status}; is the puzzle unlocked?"),
        _ => bail!("{url}: {status}\n{}", body.trim()),
    }
}

fn session() -> Result<String> {
    if let Ok(session) = env::var(SESSION_ENV)
        && !session.trim().is_empty()
    {
        return Ok(session.trim().to_owned());
    }
    let file = env::var_os("HOME").map(|home| PathBuf::from(home).join(SESSION_FILE));
    if let Some(session) = file.and_then(|file| fs::read_to_string(file).ok())
        && !session.trim().is_empty()
    {
        return Ok(session.trim().to_owned());
    }
    bail!(
        "No session cookie found. Log in at adventofcode.com, copy the `session` \
         cookie from the browser's developer tools and either export it as \
         {SESSION_ENV} or save it in ~/{SESSION_FILE}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(message: &str) -> String {
        format!("<main><article><p>{message}</p></article></main>")
    }

    #[test]
    fn verdicts() {
        let parse = |message| Verdict::parse(&page(message));
        assert_eq!(
            parse("That's the right answer! You are one gold star closer."),
            Verdict::Correct
        );
        assert_eq!(
            parse("That's not the right answer; your answer is too high."),
            Verdict::Wrong(Some(Hint::TooHigh))
        );
        assert_eq!(
            parse("That's not the right answer. If you're stuck, ..."),
            Verdict::Wrong(None)
        );
        assert!(matches!(
            parse("You gave an answer too recently; you have 42s left to wait."),
            Verdict::Wait(_)
        ));
        assert_eq!(
            parse("You don't seem to be solving the right level.  Did you already complete it?"),
            Verdict::AlreadySolved
        );
    }
}
