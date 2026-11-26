//! When puzzles unlock: midnight US Eastern time, which is 05:00 UTC in December.

use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aoc::Day;

/// 2026-12-01T05:00:00Z, when day 1 unlocks.
const FIRST_UNLOCK: u64 = 1_796_101_200;
const DAY: Duration = Duration::from_hours(24);
const HOUR: Duration = Duration::from_hours(1);

fn unlock_time(day: Day) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(FIRST_UNLOCK) + DAY * u32::from(day.get() - 1)
}

/// Time left until `day` unlocks, or `None` once it has.
pub fn until_unlock(day: Day) -> Option<Duration> {
    unlock_time(day)
        .duration_since(SystemTime::now())
        .ok()
        .filter(|left| !left.is_zero())
}

/// The puzzle that unlocked less than 24 hours ago.
pub fn today() -> Option<Day> {
    let now = SystemTime::now();
    Day::all().find(|&day| {
        now.duration_since(unlock_time(day))
            .is_ok_and(|since| since < DAY)
    })
}

/// The puzzle unlocking within the hour, else [`today`]'s.
pub fn upcoming() -> Option<Day> {
    Day::all()
        .find(|&day| until_unlock(day).is_some_and(|left| left <= HOUR))
        .or_else(today)
}

/// Blocks until `day` unlocks, showing a countdown.
pub fn wait_for_unlock(day: Day) {
    if until_unlock(day).is_none() {
        return;
    }
    while let Some(left) = until_unlock(day) {
        print!("\rDay {} unlocks in {} ", day.get(), format_countdown(left));
        let _ = io::stdout().flush();
        thread::sleep(left.min(Duration::from_secs(1)));
    }
    println!("\rDay {} unlocked!            ", day.get());
    // Leeway for a local clock that runs slightly ahead of the server's.
    thread::sleep(Duration::from_secs(2));
}

/// `hh:mm:ss`, rounded up to whole seconds.
pub fn format_countdown(left: Duration) -> String {
    let secs = left.as_secs() + u64::from(left.subsec_nanos() > 0);
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_times() {
        let day_one = UNIX_EPOCH + Duration::from_secs(FIRST_UNLOCK);
        assert_eq!(unlock_time(Day::new(1)), day_one);
        assert_eq!(unlock_time(Day::new(3)), day_one + 2 * DAY);
    }

    #[test]
    fn countdown() {
        assert_eq!(
            format_countdown(Duration::from_millis(3_661_500)),
            "01:01:02"
        );
    }
}
