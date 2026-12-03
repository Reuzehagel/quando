//! quando: dates in typed English. [`dates`] finds every date in a sentence ("call me tomorrow at 5"), and
//! [`parse`] reads one todo line ("dentist fri 9 #health") as a title, a date, a list, and the spans an editor
//! highlights while you type.

// The README's example runs as a doctest, so it can't go stale.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

mod calendar;
mod date;
mod todo;
mod words;
#[cfg(any(test, target_arch = "wasm32"))]
mod wasm;

use calendar::{civil_from_days, days_from_civil};
use date::{read_date, resolve};
pub use todo::{parse, parse_with, Parsed, Repeat, Unit};
use words::Text;

/// A wall-clock time with no zone: quando reads the line in the zone `now` is in, and leaves zones to the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// What a date phrase means. quando has no time zones, so an amount of real time ("in 4h") stays an amount for a
/// caller that has them to add to the real now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum When {
    /// A wall-clock date, the same in any zone: "fri 9", "tomorrow", "in 3 days". Without a time it is the whole day,
    /// and `date` says 00:00.
    Local { date: DateTime, has_time: bool },
    /// "in 4h", "+15min", "in 1d 2h", "now": `days` on the calendar at now's wall-clock time, then `minutes` of real
    /// time, as Temporal's `zonedNow.add({ days, minutes })` counts them. Months are already counted into `days`.
    After { days: i64, minutes: i64 },
}

impl When {
    /// The date on a clock with no daylight saving: an `After` across a change is an hour off. For a caller with no
    /// zones. `now` must be the one the phrase was read against, since an `After` counts from it; this date is also
    /// the order to sort `When`s by.
    pub fn naive(self, now: DateTime) -> DateTime {
        match self {
            When::Local { date, .. } => date,
            When::After { days, minutes } => {
                let at = (days_from_civil(now.year, now.month, now.day) + days) * 1440 + now.hour as i64 * 60 + now.minute as i64 + minutes;
                let (year, month, day) = civil_from_days(at.div_euclid(1440));
                DateTime { year, month, day, hour: (at.rem_euclid(1440) / 60) as u8, minute: at.rem_euclid(60) as u8 }
            }
        }
    }

    /// An `After` always has one.
    pub fn has_time(self) -> bool {
        !matches!(self, When::Local { has_time: false, .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpanKind {
    Date,
    Repeat,
    List,
    Tag,
    Priority,
    /// `~name`: quando finds the marker; which status it names is the caller's to match.
    Status,
}

/// A part of the line that was read as something; `start..end` are byte offsets into the input.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: SpanKind,
}

/// The readings that depend on who is typing. The default reads dates day first, as Europe writes them, and lets
/// them fall in the past; [`Options::todo`] reads as a todo app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// "3/12" is 12 March, as the US writes it, not 3 December. A date that only reads one way ("5/31", "31/5")
    /// reads that way regardless.
    pub month_first: bool,
    /// Never before today: a time that has passed is tomorrow, "this month" is today rather than the 1st.
    pub forward: bool,
    /// A bare hour from 1 to 7 ("at 5", "fri 5") is the afternoon. "5am" and "05:00" still mean what they say.
    pub bare_hour_pm: bool,
    /// The day "end of week" falls on, 0 being Sunday (the default); 5 for a working week. Weeks start on Monday.
    pub week_end: u8,
}

impl Options {
    /// For a todo app: a task is due ahead, and nobody plans one for 5 in the morning.
    pub const fn todo() -> Options {
        Options { month_first: false, forward: true, bare_hour_pm: true, week_end: 0 }
    }
}

/// A date found in text: `start..end` are byte offsets into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Found {
    pub start: usize,
    pub end: usize,
    pub when: When,
}

/// Every date in `text`, in order, as of `now`.
pub fn dates(text: &str, now: DateTime, o: &Options) -> Vec<Found> {
    let t = Text::new(text);
    let mut found = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let Some(m) = read_date(&t, i, o, false) else {
            i += 1;
            continue;
        };
        let (start, end) = (m.start, m.end);
        found.push(Found { start, end, when: resolve(m, now, o) });
        while i < t.len() && t[i].start < end {
            i += 1;
        }
    }
    found
}
