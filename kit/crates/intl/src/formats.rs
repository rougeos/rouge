//! Dates, times, relative times, lists, durations, percents and currencies: what is told of a
//! value, in which units, and its plain form (`2026-12-18 14:05`), which needs no file, so that a
//! program can write its journal before the desktop is there. How a language writes them is in
//! `data.rs`.

use std::time::{SystemTime, UNIX_EPOCH};

use fixed_decimal::Decimal;
use icu_calendar::types::RataDie;
use icu_calendar::{Date, Iso};
use icu_decimal::DecimalFormatter;
use icu_locale_core::Locale;

use crate::data::{FormatData, ListKind, Written};
use crate::language::{digits, round};

// ------------------------------------------------------------------ time

const DAY_MS: i64 = 86_400_000;
/// 1970-01-01 in ICU4X's count of days.
const EPOCH: i64 = 719_163;
/// The furthest moment from 1970, as JavaScript's `Date` has it.
const FURTHEST_MS: i64 = 100_000_000 * DAY_MS;

/// Where the time of day comes from.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Clock {
    /// The machine's time, in the machine's zone.
    #[default]
    Machine,
    /// Always the same moment and zone, in minutes east of UTC: for pictures and tests.
    Fixed { now: SystemTime, minutes_east: i32 },
}

impl Clock {
    fn now(self) -> i64 {
        match self {
            Clock::Machine => millis(SystemTime::now()),
            Clock::Fixed { now, .. } => millis(now),
        }
    }

    /// What a clock on the wall shows at a moment.
    fn wall(self, ms: i64) -> Wall {
        let ms = ms.clamp(-FURTHEST_MS, FURTHEST_MS);
        Wall::of(ms + match self {
            Clock::Machine => machine_s_zone(ms),
            Clock::Fixed { minutes_east, .. } => i64::from(minutes_east) * 60_000,
        })
    }
}

/// A moment in milliseconds since 1970.
pub(crate) fn millis(time: SystemTime) -> i64 {
    let ms = |d: std::time::Duration| d.as_millis().min(FURTHEST_MS as u128) as i64;
    time.duration_since(UNIX_EPOCH).map_or_else(|e| -ms(e.duration()), ms)
}

/// How far east of UTC the machine's zone is at a moment, in milliseconds.
fn machine_s_zone(ms: i64) -> i64 {
    unsafe extern "C" {
        fn tzset();
    }
    let seconds = ms.div_euclid(1000) as libc::time_t;
    // SAFETY: both pointers are to values of this function; `tm` is plain data.
    unsafe {
        let mut wall: libc::tm = std::mem::zeroed();
        // Sees a zone that was changed since the program started.
        tzset();
        if libc::localtime_r(&seconds, &mut wall).is_null() {
            return 0;
        }
        wall.tm_gmtoff as i64 * 1000
    }
}

pub(crate) struct Wall {
    /// Days since 1970-01-01.
    day: i64,
    pub date: Date<Iso>,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    ms: u16,
}

impl Wall {
    fn of(ms: i64) -> Wall {
        let (day, of_day) = (ms.div_euclid(DAY_MS), ms.rem_euclid(DAY_MS));
        Wall {
            day,
            date: Date::from_rata_die(RataDie::new(day + EPOCH), Iso),
            hour: (of_day / 3_600_000) as u8,
            minute: (of_day / 60_000 % 60) as u8,
            second: (of_day / 1000 % 60) as u8,
            ms: (of_day % 1000) as u16,
        }
    }

    fn plain_date(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.date.year().extended_year(), self.date.month().ordinal, self.date.day_of_month().0)
    }

    fn plain_time(&self, has_seconds: bool) -> String {
        let seconds = if has_seconds { format!(":{:02}", self.second) } else { String::new() };
        format!("{:02}:{:02}{seconds}", self.hour, self.minute)
    }
}

/// A time as another process gets it: `2026-12-18T14:05:00Z`.
pub(crate) fn to_iso(ms: i64) -> String {
    let wall = Wall::of(ms.clamp(-FURTHEST_MS, FURTHEST_MS));
    let ms = if wall.ms > 0 { format!(".{:03}", wall.ms) } else { String::new() };
    format!("{}T{}{ms}Z", wall.plain_date(), wall.plain_time(true))
}

/// Reads what [`to_iso`] writes: UTC, to the second or finer.
pub(crate) fn from_iso(text: &str) -> Option<i64> {
    let number = |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse::<i64>().ok())?;
    let part = |from: usize, to: usize| number(text.get(from..to)?);
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let (hour, minute, second) = (part(11, 13)?, part(14, 16)?, part(17, 19)?);
    let marks = [4, 7, 10, 13, 16].map(|at| text.as_bytes()[at]);
    if marks != *b"--T::" || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let ms = match text[19..].strip_suffix('Z')? {
        "" => 0,
        fraction => {
            let digits = fraction.strip_prefix('.').filter(|d| d.len() <= 9 && number(d).is_some())?;
            number(&format!("{digits:0<3}")[..3])?
        }
    };
    let day = Date::try_new_iso(year as i32, month as u8, day as u8).ok()?.to_rata_die().to_i64_date() - EPOCH;
    Some(day * DAY_MS + ((hour * 60 + minute) * 60 + second) * 1000 + ms)
}

// ------------------------------------------------------------------ the formats

/// The formats of one language in one region.
pub(crate) struct Formats {
    pub data: Option<FormatData>,
    pub clock: Clock,
    locale: Locale,
    decimal: DecimalFormatter,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Unit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Formats {
    /// The words are `language`'s; the region and its settings (the calendar, the digits, the
    /// clock's hours) are those of `formats`.
    pub fn new(language: &Locale, formats: &Locale) -> Formats {
        let mut locale = language.clone();
        locale.id.region = formats.id.region.or(language.id.region);
        locale.extensions = formats.extensions.clone();
        let decimal = DecimalFormatter::try_new((&locale).into(), Default::default()).expect("ICU4X's data has a fallback for every language");
        Formats { data: None, clock: Clock::Machine, locale, decimal }
    }

    /// As the language writes it, when there is a file and the file has it.
    fn written(&self, write: impl FnOnce(&dyn Written, &Locale) -> Option<String>) -> Option<String> {
        write(self.data.as_ref()?.0.as_ref(), &self.locale)
    }

    /// A date (its fields and length), a time (its precision) or both, with MF2's names for each;
    /// an empty one is the default: year, month and day, of medium length, to the minute.
    pub fn date_time(&self, ms: i64, date: Option<(&str, &str)>, precision: Option<&str>) -> String {
        let wall = self.clock.wall(ms);
        self.written(|data, locale| data.date_time(locale, &wall, date, precision)).unwrap_or_else(|| {
            let date = date.map(|_| wall.plain_date());
            let time = precision.map(|p| wall.plain_time(p == "second"));
            [date, time].into_iter().flatten().collect::<Vec<_>>().join(" ")
        })
    }

    /// How long ago, or in how long: "now" within a minute, then minutes, hours, and from a day
    /// on the days of the calendar ("yesterday"), weeks, months, years.
    pub fn relative(&self, ms: i64, is_short: bool) -> String {
        let now = self.clock.now();
        let seconds = ms.saturating_sub(now) / 1000;
        let days = (self.clock.wall(ms).day - self.clock.wall(now).day).abs().max(1);
        let (unit, n) = match (seconds.abs(), days) {
            (0..60, _) => (Unit::Second, 0),
            (s @ 60..3600, _) => (Unit::Minute, s / 60),
            (s @ 3600..86_400, _) => (Unit::Hour, s / 3600),
            (_, 1..7) => (Unit::Day, days),
            (_, 7..30) => (Unit::Week, days / 7),
            (_, 30..365) => (Unit::Month, ((days as f64 / 30.44) as i64).max(1)),
            _ => (Unit::Year, ((days as f64 / 365.25) as i64).max(1)),
        };
        let n = Decimal::from(n * seconds.signum());
        self.written(|data, locale| data.relative(locale, unit, n, is_short)).unwrap_or_else(|| self.date_time(ms, Some(("", "")), Some("")))
    }

    /// "Ada, Grace and Linus", or with "or".
    pub fn list(&self, texts: &[String], is_or: bool) -> String {
        let kind = if is_or { ListKind::Or } else { ListKind::And };
        self.written(|data, locale| data.list(locale, texts, kind)).unwrap_or_else(|| texts.join(", "))
    }

    /// A length of time, by its two largest units ("1 hr, 5 min", "1 hour, 5 minutes"), or as a
    /// player shows it ("1:05:00").
    pub fn duration(&self, seconds: f64, style: &str) -> String {
        // Whole seconds; nothing is shorter than none.
        let seconds = seconds as u64;
        if style == "clock" {
            return self.clock_duration(seconds);
        }
        const UNITS: [(u64, &str, &str); 4] = [(86_400, "day", "d"), (3600, "hour", "h"), (60, "minute", "min"), (1, "second", "s")];
        let largest = UNITS.iter().position(|(length, ..)| seconds >= *length).unwrap_or(UNITS.len() - 1);
        let mut rest = seconds;
        let mut parts = Vec::new();
        for (length, name, plain) in UNITS.iter().skip(largest).take(2) {
            let n = rest / length;
            rest %= length;
            if n > 0 || parts.is_empty() {
                parts.push((n, *name, *plain));
            }
        }
        let written = self.written(|data, locale| {
            let (width, kind) = if style == "long" { ("long", ListKind::Units) } else { ("short", ListKind::ShortUnits) };
            let units = parts.iter().map(|(n, name, _)| data.unit(locale, *n, &format!("{width}-{name}"), &self.decimal));
            data.list(locale, &units.collect::<Option<Vec<_>>>()?, kind)
        });
        written.unwrap_or_else(|| parts.iter().map(|(n, _, plain)| format!("{n} {plain}")).collect::<Vec<_>>().join(" "))
    }

    fn clock_duration(&self, seconds: u64) -> String {
        let padded = |n: u64, width: i16| {
            let mut n = Decimal::from(n);
            n.absolute.pad_start(width);
            self.decimal.format(&n).to_string()
        };
        // The separator is the language's. What comes first is written with no zero before it.
        let separator = self.written(|data, locale| data.clock_separator(locale));
        let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        let parts = if h > 0 { vec![padded(h, 1), padded(m, 2), padded(s, 2)] } else { vec![padded(m, 1), padded(s, 2)] };
        parts.join(separator.as_deref().unwrap_or(":"))
    }

    /// A share of one: 0.42 is "42%".
    pub fn percent(&self, n: f64) -> String {
        let Some(mut share) = digits(n) else { return format!("{n}%") };
        share.multiply_pow10(2);
        round(&mut share, 0);
        self.written(|data, locale| data.percent(locale, &share)).unwrap_or_else(|| format!("{share}%"))
    }

    /// An amount of a currency, given by its code, with as many digits as the currency has.
    pub fn currency(&self, n: f64, code: &str) -> String {
        let Some(amount) = digits(n) else { return format!("{code} {n}") };
        self.written(|data, locale| data.currency(locale, &amount, code)).unwrap_or_else(|| format!("{code} {amount}"))
    }
}
