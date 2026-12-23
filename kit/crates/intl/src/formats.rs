//! Dates, times, relative times, lists, durations, percents and currencies, as a language and a
//! region write them. Beside `language.rs` this is the only module that names ICU4X.
//!
//! How each language writes them is in one file, which the image's programs map and a sandboxed
//! app carries ([`FormatData`]). With no file every format has a plain form (`2026-12-18 14:05`),
//! so that a program can write its journal before the desktop is there.
//!
//! What comes from `icu_experimental`, whose interface may change at each release: relative times,
//! the names of units, percents and currencies.

use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use fixed_decimal::Decimal;
use icu_calendar::types::RataDie;
use icu_calendar::{Date, Iso};
use icu_datetime::fieldsets::builder::{DateFields, FieldSetBuilder};
use icu_datetime::options::{Length, TimePrecision};
use icu_datetime::DateTimeFormatter;
use icu_decimal::provider::{DecimalDigitsV1, DecimalSymbolsV1};
use icu_decimal::DecimalFormatter;
use icu_experimental::dimension::currency::formatter::CurrencyFormatter;
use icu_experimental::dimension::currency::CurrencyType;
use icu_experimental::dimension::percent::formatter::PercentFormatter;
use icu_experimental::dimension::provider::units::categorized_display_names::UnitsNamesDurationCoreV1;
use icu_experimental::duration::provider::UnitsDurationDigitalV1;
use icu_experimental::relativetime::options::Numeric;
use icu_experimental::relativetime::{RelativeTimeFormatter, RelativeTimeFormatterOptions};
use icu_list::options::{ListFormatterOptions, ListLength};
use icu_list::ListFormatter;
use icu_locale_core::{DataLocale, Locale};
use icu_locale_fallback::LocaleFallbacker;
use icu_plurals::provider::PluralsCardinalV1;
use icu_plurals::PluralRules;
use icu_provider::prelude::*;
use icu_provider_adapters::fallback::LocaleFallbackProvider;
use icu_provider_blob::BlobDataProvider;
use icu_time::{DateTime, Time};
use serde::Deserialize;
use yoke::Yokeable;

use crate::language::{digits, round};

// ------------------------------------------------------------------ the data

/// How every language writes dates, lists and the rest: the file that `kit-intl-data` makes.
#[derive(Clone)]
pub struct FormatData(Arc<LocaleFallbackProvider<BlobDataProvider>>);

impl FormatData {
    /// Opens the file. It is mapped, so that the programs that open it share its memory, and it
    /// stays mapped until the program ends: open it once. The file must never be written to in
    /// place, as one of the image never is.
    pub fn open(path: impl AsRef<Path>) -> io::Result<FormatData> {
        let file = File::open(path)?;
        let length = file.metadata()?.len() as usize;
        // SAFETY: a new mapping of an open file, read-only, that is never unmapped. Nothing writes
        // to the file (see above), so the bytes do not change under the slice.
        let bytes: &'static [u8] = unsafe {
            let start = libc::mmap(std::ptr::null_mut(), length, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0);
            if start == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }
            std::slice::from_raw_parts(start.cast(), length)
        };
        FormatData::included(bytes)
    }

    /// The same file, carried by the program: `include_bytes!`.
    pub fn included(bytes: &'static [u8]) -> io::Result<FormatData> {
        let file = BlobDataProvider::try_new_from_static_blob(bytes).map_err(io::Error::other)?;
        let data = FormatData(Arc::new(LocaleFallbackProvider::new(file, LocaleFallbacker::new().static_to_owned())));
        // A file made for another release of ICU4X opens, and has nothing that is asked of it.
        ListFormatter::try_new_and_unstable(&data, Default::default(), Default::default()).map_err(io::Error::other)?;
        Ok(data)
    }
}

/// The plural rules and the number symbols are compiled in, and left out of the file.
impl<M> DataProvider<M> for FormatData
where
    M: DataMarker,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    fn load(&self, req: DataRequest) -> Result<DataResponse<M>, DataError> {
        fn compiled_in<C: DataMarker, M: DataMarker>(from: &impl DataProvider<C>, req: DataRequest) -> Result<DataResponse<M>, DataError> {
            let DataResponse { metadata, payload } = from.load(req)?;
            Ok(DataResponse { metadata, payload: payload.dynamic_cast()? })
        }
        match M::INFO.id {
            id if id == DecimalSymbolsV1::INFO.id => compiled_in::<DecimalSymbolsV1, M>(&icu_decimal::provider::Baked, req),
            id if id == DecimalDigitsV1::INFO.id => compiled_in::<DecimalDigitsV1, M>(&icu_decimal::provider::Baked, req),
            id if id == PluralsCardinalV1::INFO.id => compiled_in::<PluralsCardinalV1, M>(&icu_plurals::provider::Baked, req),
            _ => self.0.as_deserializing().load(req),
        }
    }
}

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

struct Wall {
    /// Days since 1970-01-01.
    day: i64,
    date: Date<Iso>,
    hour: u8,
    minute: u8,
    second: u8,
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
enum Unit {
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

    /// A date, a time or both, with MF2's names for their options; what is not given is the
    /// default: year, month and day, of medium length, to the minute.
    pub fn date_time(&self, ms: i64, date: Option<(&str, &str)>, precision: Option<&str>) -> String {
        let wall = self.clock.wall(ms);
        let written = || {
            let mut fields = FieldSetBuilder::new();
            if let Some((date_fields, length)) = date {
                fields.date_fields = Some(match date_fields {
                    "year-month-day-weekday" => DateFields::YMDE,
                    "month-day" => DateFields::MD,
                    "month-day-weekday" => DateFields::MDE,
                    "year-month" => DateFields::YM,
                    "weekday" => DateFields::E,
                    _ => DateFields::YMD,
                });
                fields.length = Some(match length {
                    "long" => Length::Long,
                    "short" => Length::Short,
                    _ => Length::Medium,
                });
            }
            fields.time_precision = precision.map(|p| if p == "second" { TimePrecision::Second } else { TimePrecision::Minute });
            let fields = fields.build_composite_datetime().ok()?;
            let formatter = DateTimeFormatter::try_new_unstable(self.data.as_ref()?, (&self.locale).into(), fields).ok()?;
            let time = Time::try_new(wall.hour, wall.minute, wall.second, 0).ok()?;
            Some(formatter.format(&DateTime { date: wall.date, time }).to_string())
        };
        written().unwrap_or_else(|| {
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
            (_, 30..365) => (Unit::Month, (days as f64 / 30.44) as i64),
            _ => (Unit::Year, (days as f64 / 365.25) as i64),
        };
        let n = Decimal::from(n.max(if unit == Unit::Second { 0 } else { 1 }) * seconds.signum());
        self.written_relative(unit, n, is_short).unwrap_or_else(|| self.date_time(ms, Some(("", "")), Some("")))
    }

    fn written_relative(&self, unit: Unit, n: Decimal, is_short: bool) -> Option<String> {
        use RelativeTimeFormatter as R;
        let data = self.data.as_ref()?;
        // Words for now, yesterday and tomorrow. "Last month" would be wrong of 35 days ago.
        let has_words = matches!(unit, Unit::Second | Unit::Day);
        let options = RelativeTimeFormatterOptions::default().with_numeric(if has_words { Numeric::Auto } else { Numeric::Always });
        let locale = (&self.locale).into();
        let formatter = match (unit, is_short) {
            (Unit::Second, false) => R::try_new_long_second_unstable(data, locale, options),
            (Unit::Second, true) => R::try_new_short_second_unstable(data, locale, options),
            (Unit::Minute, false) => R::try_new_long_minute_unstable(data, locale, options),
            (Unit::Minute, true) => R::try_new_short_minute_unstable(data, locale, options),
            (Unit::Hour, false) => R::try_new_long_hour_unstable(data, locale, options),
            (Unit::Hour, true) => R::try_new_short_hour_unstable(data, locale, options),
            (Unit::Day, false) => R::try_new_long_day_unstable(data, locale, options),
            (Unit::Day, true) => R::try_new_short_day_unstable(data, locale, options),
            (Unit::Week, false) => R::try_new_long_week_unstable(data, locale, options),
            (Unit::Week, true) => R::try_new_short_week_unstable(data, locale, options),
            (Unit::Month, false) => R::try_new_long_month_unstable(data, locale, options),
            (Unit::Month, true) => R::try_new_short_month_unstable(data, locale, options),
            (Unit::Year, false) => R::try_new_long_year_unstable(data, locale, options),
            (Unit::Year, true) => R::try_new_short_year_unstable(data, locale, options),
        };
        Some(formatter.ok()?.format(n).to_string())
    }

    /// "Ada, Grace and Linus", or with "or".
    pub fn list(&self, texts: &[String], is_or: bool) -> String {
        let written = || {
            let (data, locale) = (self.data.as_ref()?, (&self.locale).into());
            let options = Default::default();
            let formatter = if is_or { ListFormatter::try_new_or_unstable(data, locale, options) } else { ListFormatter::try_new_and_unstable(data, locale, options) };
            Some(formatter.ok()?.format(texts.iter()).to_string())
        };
        written().unwrap_or_else(|| texts.join(", "))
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
        let written = || {
            let data = self.data.as_ref()?;
            let (width, length) = if style == "long" { ("long", ListLength::Wide) } else { ("short", ListLength::Short) };
            let units: Vec<String> = parts.iter().map(|(n, name, _)| self.unit(data, *n, name, width)).collect::<Option<_>>()?;
            let list = ListFormatter::try_new_unit_unstable(data, (&self.locale).into(), ListFormatterOptions::default().with_length(length)).ok()?;
            Some(list.format(units.iter()).to_string())
        };
        written().unwrap_or_else(|| parts.iter().map(|(n, _, plain)| format!("{n} {plain}")).collect::<Vec<_>>().join(" "))
    }

    /// "5 min" or "5 minutes". ICU4X's own formatter of units takes a unit only from data that is
    /// compiled in, so its names are read here.
    fn unit(&self, data: &FormatData, n: u64, name: &str, width: &str) -> Option<String> {
        let (locale, attributes) = (DataLocale::from(&self.locale.id), format!("{width}-{name}"));
        let id = DataIdentifierBorrowed::for_marker_attributes_and_locale(DataMarkerAttributes::try_from_str(&attributes).ok()?, &locale);
        let names: DataResponse<UnitsNamesDurationCoreV1> = data.load(DataRequest { id, ..Default::default() }).ok()?;
        let plural = PluralRules::try_new_cardinal((&self.locale).into()).ok()?;
        let n = Decimal::from(n);
        Some(names.payload.get().get((&n).into(), &plural).interpolate((self.decimal.format(&n),)).to_string())
    }

    fn clock_duration(&self, seconds: u64) -> String {
        let locale = DataLocale::from(&self.locale.id);
        let request = DataRequest { id: DataIdentifierBorrowed::for_locale(&locale), ..Default::default() };
        let digital: Option<DataResponse<UnitsDurationDigitalV1>> = self.data.as_ref().and_then(|data| data.load(request).ok());
        let separator = digital.as_ref().map_or(":", |d| &d.payload.get().separator);
        let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        let padded = |n: u64, width: i16| {
            let mut n = Decimal::from(n);
            n.absolute.pad_start(width);
            n
        };
        // The separator is the language's. What comes first is written with no zero before it.
        let parts = if h > 0 { vec![(h, 1), (m, 2), (s, 2)] } else { vec![(m, 1), (s, 2)] };
        let parts = parts.into_iter().map(|(n, width)| self.decimal.format(&padded(n, width)).to_string());
        parts.collect::<Vec<_>>().join(separator)
    }

    /// A share of one: 0.42 is "42%".
    pub fn percent(&self, n: f64) -> String {
        let Some(mut share) = digits(n) else { return format!("{n}%") };
        share.multiply_pow10(2);
        round(&mut share, 0);
        let written = || {
            let formatter = PercentFormatter::try_new_unstable(self.data.as_ref()?, (&self.locale).into(), Default::default()).ok()?;
            Some(formatter.format(&share).to_string())
        };
        written().unwrap_or_else(|| format!("{share}%"))
    }

    /// An amount of a currency, given by its code, with as many digits as the currency has.
    pub fn currency(&self, n: f64, code: &str) -> String {
        let Some(amount) = digits(n) else { return format!("{code} {n}") };
        let written = || {
            let currency = CurrencyType::try_from_str(code).ok()?;
            let formatter = CurrencyFormatter::try_new_symbol_unstable(self.data.as_ref()?, (&self.locale).into(), currency, Default::default()).ok()?;
            Some(formatter.format_fixed_decimal(&amount).to_string())
        };
        written().unwrap_or_else(|| format!("{code} {amount}"))
    }
}
