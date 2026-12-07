mod common;

use common::{datetime, stamp};
use quando::{dates, parse, DateTime, Options, Parsed, SpanKind, Unit, When};
use serde_json::{json, Value};

/// Readings that were wrong once, on Friday 2026-11-20 at 14:00: (line, date, title).
#[test]
fn fixed() {
    let now = datetime("2026-11-20T14:00");
    for (s, date, title) in [
        // this November's 1st has passed
        ("dentist in November", "2026-11-20T00:00", "dentist"),
        ("dentist in November 2026", "2026-11-01T00:00", "dentist"),
        // the midnight that ends tonight
        ("dentist tonight at 12", "2026-11-21T00:00", "dentist"),
        ("midnight tonight", "2026-11-21T00:00", ""),
        ("12 at night", "2026-11-21T00:00", ""),
        ("tonight at 11", "2026-11-20T23:00", ""),
        // the repeat says the day, so a bare hour is its time
        ("standup every monday 9", "2026-11-23T09:00", "standup"),
        ("gym every day 7", "2026-11-20T19:00", "gym"),
        // due by the end of a range
        ("report tomorrow until 5pm", "2026-11-21T17:00", "report"),
        // a number that counts something is no range's end
        ("dentist nov 27 - 30 euro", "2026-11-27T00:00", "dentist - 30 euro"),
        ("sale nov 27 - 30% off", "2026-11-27T00:00", "sale - 30% off"),
        ("call nov 27 - 30 minutes", "2026-11-27T00:00", "call - 30 minutes"),
        ("conference nov 27 - 30 in Berlin", "2026-11-27T00:00", "conference in Berlin"),
        // a dotted half of the day
        ("dinner 24 October, 9 p.m.", "2027-10-24T21:00", "dinner"),
        ("call 9 a.m. tomorrow", "2026-11-21T09:00", "call"),
        // a weekday in a named week
        ("review friday this week", "2026-11-20T00:00", "review"),
        ("review monday next week", "2026-11-23T00:00", "review"),
        ("review friday of next week at 9am", "2026-11-27T09:00", "review"),
        ("review tuesday, last week", "2026-11-10T00:00", "review"),
        // a 24-hour time without its colon, after "at" or a day
        ("Ortho today at 1515", "2026-11-20T15:15", "Ortho"),
        ("call tomorrow at 0530", "2026-11-21T05:30", "call"),
        ("Message Shauna wed 1600", "2026-11-25T16:00", "Message Shauna"),
        ("call tmr 0930", "2026-11-21T09:30", "call"),
        ("ticket 1515 today", "2026-11-20T00:00", "ticket 1515"),
        ("dentist 27th nov 2027 1515", "2027-11-27T15:15", "dentist"),
        // a time range's start takes the half of the day its end says
        ("call 8 - 11pm", "2026-11-20T20:00", "call"),
        ("gym 1pm-3", "2026-11-21T13:00", "gym"),
        ("lunch 12-3pm", "2026-11-21T12:00", "lunch"),
        ("meeting between 3:30-4:30pm", "2026-11-20T15:30", "meeting"),
        ("party 10 - 11 at night", "2026-11-20T22:00", "party"),
        ("shift 11-3am", "2026-11-20T23:00", "shift"),
        ("timeoff monday 7 to 9am", "2026-11-23T07:00", "timeoff"),
        ("bring 5pm - 3 people", "2026-11-20T17:00", "bring - 3 people"),
        ("bring 5pm - 3 kids", "2026-11-20T17:00", "bring - 3 kids"),
        ("bring 5pm - 3 kids @home", "2026-11-20T17:00", "bring - 3 kids"),
        // behind us
        ("deadline was last night", "2026-11-19T00:00", "deadline was"),
        ("trip last weekend", "2026-11-14T00:00", "trip"),
        // a decimal amount, a year before its month
        ("call in 1.5 hours", "2026-11-20T15:30", "call"),
        ("trip 2027 August", "2027-08-01T00:00", "trip"),
        ("trip 2027 aug 10", "2027-08-10T00:00", "trip"),
    ] {
        let p = parse(s, now, &[]);
        assert_eq!(p.when.map(|w| w.naive(now)), Some(datetime(date)), "{s}");
        assert_eq!(p.title, title, "{s}");
    }
    // a repeat counts in the units an amount does, and keeps its count on a weekday
    let every = |s| parse(s, now, &[]).repeat.map(|r| (r.every, r.unit, r.weekday));
    assert_eq!(every("gym every 2 wks"), Some((2, Unit::Week, None)));
    assert_eq!(every("bins every 2 mondays"), Some((2, Unit::Week, Some(1))));
    // a weekday repeat with no date starts on a weekday
    for now in ["2026-11-21T10:00", "2026-11-22T10:00"] {
        assert_eq!(parse("standup every weekday", datetime(now), &[]).when.map(|w| w.naive(datetime(now))), Some(datetime("2026-11-23T00:00")), "{now}");
    }
}

/// `dates` finds every date in free text; the default options let dates fall in the past, `todo()` reads as `parse` does.
#[test]
fn options() {
    let now = datetime("2026-11-20T14:00");
    fn found<'a>(s: &'a str, o: &Options) -> Vec<(&'a str, DateTime)> {
        dates(s, datetime("2026-11-20T14:00"), o).iter().map(|f| (&s[f.start..f.end], f.when.naive(datetime("2026-11-20T14:00")))).collect()
    }
    let general = Options::default();
    assert_eq!(found("call me 3/12 at 5, or else friday", &general), [("3/12 at 5", datetime("2026-12-03T05:00")), ("friday", datetime("2026-11-27T00:00"))]);
    assert_eq!(found("3/12", &Options { month_first: true, ..general })[0].1, datetime("2027-03-12T00:00"));
    assert_eq!(found("call me 3/12 at 5", &Options::todo()), [("3/12 at 5", datetime("2026-12-03T17:00"))]);
    // a passed time stays today, and "this month" is its 1st, unless looking forward
    assert_eq!(found("at 9", &general), [("at 9", datetime("2026-11-20T09:00"))]);
    assert_eq!(found("this month", &general), [("this month", datetime("2026-11-01T00:00"))]);
    // only one order is a date, so the option doesn't matter
    assert_eq!(found("5/31", &Options::todo())[0].1, datetime("2027-05-31T00:00"));
    assert_eq!(found("31/5", &general)[0].1, datetime("2027-05-31T00:00"));
    // "end of week" is whichever day the user's week ends on; on Friday the 20th:
    assert_eq!(found("end of week", &general), [("end of week", datetime("2026-11-22T00:00"))]);
    assert_eq!(found("end of the week", &general)[0].1, datetime("2026-11-22T00:00"));
    assert_eq!(found("end of next week", &general)[0].1, datetime("2026-11-29T00:00"));
    let friday = Options { week_end: 5, ..Options::todo() };
    assert_eq!(found("end of this week", &friday)[0].1, datetime("2026-11-20T00:00"));
    assert_eq!(found("end of next week", &friday)[0].1, datetime("2026-11-27T00:00"));
    // "last" asks for the past, even looking forward
    assert_eq!(found("last day of last week", &Options::todo())[0].1, datetime("2026-11-15T00:00"));
    // already behind on a Saturday: yesterday, or today looking forward
    let saturday = datetime("2026-11-21T10:00");
    assert_eq!(dates("end of week", saturday, &Options { week_end: 5, ..general })[0].when.naive(saturday), datetime("2026-11-20T00:00"));
    assert_eq!(dates("end of week", saturday, &friday)[0].when.naive(saturday), datetime("2026-11-21T00:00"));
    assert_eq!(parse("report end of week", now, &[]).title, "report");
}

/// The same shape as the `want` objects in cases.json.
fn to_json(p: &Parsed, now: DateTime) -> Value {
    let date = p.when.map(|w| stamp(w.naive(now), w.has_time()));
    let unit = |u: Unit| format!("{u:?}").to_lowercase();
    let repeat = p.repeat.as_ref().map(|r| {
        let mut v = json!({ "every": r.every, "unit": unit(r.unit), "fromCompletion": r.from_completion });
        if let Some(w) = r.weekday { v["weekday"] = json!(w) }
        if r.weekdays_only { v["weekdaysOnly"] = json!(true) }
        v
    });
    let kind = |k: SpanKind| format!("{k:?}").to_lowercase();
    let mut v = json!({
        "title": p.title, "date": date, "list": p.list, "tags": p.tags, "priority": p.priority, "repeat": repeat,
        "spans": p.spans.iter().map(|s| json!({ "start": s.start, "end": s.end, "kind": kind(s.kind) })).collect::<Vec<_>>(),
    });
    if let Some(When::After { days, minutes }) = p.when { v["after"] = json!({ "days": days, "minutes": minutes }) }
    v
}

/// Every line in cases.json reads as its `want`; fails with a scoreboard.
#[test]
fn cases() {
    let file: Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let now = datetime(file["now"].as_str().unwrap());
    let cases = file["cases"].as_array().unwrap();
    let mut failed = Vec::new();
    for c in cases {
        let ignored: Vec<&str> = c["ignored"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap()).collect()).unwrap_or_default();
        let got = to_json(&parse(c["input"].as_str().unwrap(), now, &ignored), now);
        if got != c["want"] {
            failed.push(format!("{}\n  want {}\n  got  {}", c["input"], c["want"], got));
        }
    }
    assert!(failed.is_empty(), "{}/{} cases pass\n\n{}", cases.len() - failed.len(), cases.len(), failed.join("\n"));
}

/// A month on from the 31st is the last day of a shorter month, not the start of the one after.
#[test]
fn months_clamp() {
    let date = |s, now| parse(s, datetime(now), &[]).when.map(|w| w.naive(datetime(now))).map(|d| (d.year, d.month, d.day));
    assert_eq!(date("next month", "2027-01-31T10:00"), Some((2027, 2, 28)));
    assert_eq!(date("in 1 year", "2028-02-29T10:00"), Some((2029, 2, 28)));
}

/// Weeks start on Monday: on a weekend, "next week" is the coming one and "this weekend" is today.
#[test]
fn weekends() {
    let date = |s, now| parse(s, datetime(now), &[]).when.map(|w| w.naive(datetime(now))).map(|d| (d.month, d.day));
    let sunday = "2026-11-22T10:00";
    assert_eq!(date("next week", sunday), Some((11, 23)));
    assert_eq!(date("next friday", sunday), Some((11, 27)));
    assert_eq!(date("this weekend", sunday), Some((11, 22)));
    assert_eq!(date("next weekend", sunday), Some((11, 28)));
    let saturday = "2026-11-21T10:00";
    assert_eq!(date("this weekend", saturday), Some((11, 21)));
    assert_eq!(date("next weekend", saturday), Some((11, 28)));
    assert_eq!(date("next saturday", saturday), Some((11, 28)));
    // "this week", "this month", "this year" start before today, so they are today
    for s in ["this week", "this month", "this year"] {
        assert_eq!(date(s, sunday), Some((11, 22)), "{s}");
    }
    assert_eq!(parse("pay rent this month", datetime(sunday), &[]).title, "pay rent");
}

/// "last" looks back from today, and an amount counts from the day it names.
#[test]
fn behind_and_from() {
    let date = |s, now| parse(s, datetime(now), &[]).when.map(|w| w.naive(datetime(now))).map(|d| (d.month, d.day));
    let saturday = "2026-11-21T10:00";
    assert_eq!(date("last friday", saturday), Some((11, 20)));
    // today's own name is a week away, either way
    assert_eq!(date("last saturday", saturday), Some((11, 14)));
    assert_eq!(date("saturday", saturday), Some((11, 28)));
    assert_eq!(date("last month", "2027-03-31T10:00"), Some((2, 28)));
    assert_eq!(date("a month after 31 jan", saturday), Some((2, 28)));
    assert_eq!(date("day before 1 march", "2028-01-10T10:00"), Some((2, 29)));
}

/// Edges the phrase files can't reach, since they share one `now`.
#[test]
fn edges() {
    let at = |s, now| parse(s, datetime(now), &[]).when.map(|w| w.naive(datetime(now))).map(|d| (d.year, d.month, d.day, d.hour));
    // a day no month has yet: February is skipped
    assert_eq!(at("the 30th", "2027-01-31T10:00"), Some((2027, 3, 30, 0)));
    assert_eq!(at("end of february", "2028-01-10T10:00"), Some((2028, 2, 29, 0)));
    // a date that is today stays today; the day before is next year's
    assert_eq!(at("nov 20", "2026-11-20T14:00"), Some((2026, 11, 20, 0)));
    assert_eq!(at("nov 19", "2026-11-20T14:00"), Some((2027, 11, 19, 0)));
    // a time that is now has passed
    assert_eq!(at("at 14:00", "2026-11-20T14:00"), Some((2026, 11, 21, 14)));
    assert_eq!(at("at 23:59", "2026-12-31T23:58"), Some((2026, 12, 31, 23)));
    assert_eq!(at("12am", "2026-12-31T14:00"), Some((2027, 1, 1, 0)));
    assert_eq!(at("in 10 hours", "2026-12-31T14:00"), Some((2027, 1, 1, 0)));
    // a moment's months are counted into its days from now's date, clamped
    assert_eq!(parse("in 1 month 1 hour", datetime("2027-01-31T10:00"), &[]).when, Some(When::After { days: 28, minutes: 60 }));
    assert_eq!(at("pay 2026-02-30", "2026-11-20T14:00"), None);
}

/// Anything typed gives an answer, never a panic: spans land on char boundaries whatever the bytes.
#[test]
fn never_panics() {
    let now = datetime("2026-11-20T14:00");
    for s in ["", " ", "#", "@", "~", "!!!!", "at", "at at 5", "every", "every other", "in 3", "3/", "/12", "31/2/2026", "nov", "29 feb 2027",
        "every 99999999999 days", "at 99", "25:00", "12am", "0pm", "ünïcödé #lïst @tâg ! morgen", "日本語 #リスト 明日\u{3000}!!", "tomorrow’s", "a\u{3000}!!\u{3000}b",
        "+", "in", "in half", "in half an", "in 1d,", "in 1d, and", "twenty-", "twenty-ninth", "thirty-ninth of may", "the", "next", "end of", "99999999mo later", "+1y",
        "-", "to", "monday -", "monday to", "- friday", "10 -", "10 to", "aug 10 to", "day", "day after", "the day before", "last", "past 2", "last day of",
        "end of the", "end of the next", "a few", "in a couple", "in about", "1-", "15sep-", "2024-", "2024/aug/", "9-jan-", "aug 5 –", "aug 5 – 7",
        "9 p", "9 p.", "9 p.m", "9 p.m.", "p.m.", "in 1.", "in 1.5", "in 999.9 hours", "12-", "8 -", "8 - 11", "1pm-", "friday next", "friday of", "2024 ", "2024 aug 99"] {
        let p = parse(s, now, &[]);
        for sp in &p.spans {
            assert!(s.is_char_boundary(sp.start) && s.is_char_boundary(sp.end), "{s:?}");
        }
    }
}
