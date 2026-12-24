//! How each language writes dates, lists and the rest: the file that `kit-intl-data` makes, and
//! ICU4X's formatters, which read it. Beside `language.rs` this is the module that knows ICU4X.
//!
//! What comes from `icu_experimental`, whose interface may change at each release: relative times,
//! the names of units, percents and currencies.

use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::Arc;

use fixed_decimal::Decimal;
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

use crate::formats::{Unit, Wall};

/// How every language writes dates, lists and the rest: the file that `kit-intl-data` makes.
#[derive(Clone)]
pub struct FormatData(pub(crate) Arc<dyn Written>);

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
        let source = Source(LocaleFallbackProvider::new(file, LocaleFallbacker::new().static_to_owned()));
        // A file made for another release of ICU4X opens, and has nothing that is asked of it.
        ListFormatter::try_new_and_unstable(&source, Default::default(), Default::default()).map_err(io::Error::other)?;
        Ok(FormatData(Arc::new(source)))
    }
}

/// What a language writes from the file; none when the file does not have it. It is a trait so that
/// a program that opens no file has none of ICU4X's formatters in it.
pub(crate) trait Written: Send + Sync {
    fn date_time(&self, locale: &Locale, wall: &Wall, date: Option<(&str, &str)>, precision: Option<&str>) -> Option<String>;
    fn relative(&self, locale: &Locale, unit: Unit, n: Decimal, is_short: bool) -> Option<String>;
    fn list(&self, locale: &Locale, texts: &[String], kind: ListKind) -> Option<String>;
    /// A number of a unit, named as the data names it: `short-minute`.
    fn unit(&self, locale: &Locale, n: u64, name: &str, decimal: &DecimalFormatter) -> Option<String>;
    fn clock_separator(&self, locale: &Locale) -> Option<String>;
    fn percent(&self, locale: &Locale, share: &Decimal) -> Option<String>;
    fn currency(&self, locale: &Locale, amount: &Decimal, code: &str) -> Option<String>;
}

#[derive(Clone, Copy)]
pub(crate) enum ListKind {
    And,
    Or,
    Units,
    ShortUnits,
}

/// The file, with a language's parents where the file has nothing for it.
struct Source(LocaleFallbackProvider<BlobDataProvider>);

/// The plural rules and the number symbols are compiled in, and left out of the file.
impl<M> DataProvider<M> for Source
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

impl Written for Source {
    fn date_time(&self, locale: &Locale, wall: &Wall, date: Option<(&str, &str)>, precision: Option<&str>) -> Option<String> {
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
        let formatter = DateTimeFormatter::try_new_unstable(self, locale.into(), fields.build_composite_datetime().ok()?).ok()?;
        let time = Time::try_new(wall.hour, wall.minute, wall.second, 0).ok()?;
        Some(formatter.format(&DateTime { date: wall.date, time }).to_string())
    }

    fn relative(&self, locale: &Locale, unit: Unit, n: Decimal, is_short: bool) -> Option<String> {
        use RelativeTimeFormatter as R;
        // Words for now, yesterday and tomorrow. "Last month" would be wrong of 35 days ago.
        let has_words = matches!(unit, Unit::Second | Unit::Day);
        let options = RelativeTimeFormatterOptions::default().with_numeric(if has_words { Numeric::Auto } else { Numeric::Always });
        let locale = locale.into();
        let formatter = match (unit, is_short) {
            (Unit::Second, false) => R::try_new_long_second_unstable(self, locale, options),
            (Unit::Second, true) => R::try_new_short_second_unstable(self, locale, options),
            (Unit::Minute, false) => R::try_new_long_minute_unstable(self, locale, options),
            (Unit::Minute, true) => R::try_new_short_minute_unstable(self, locale, options),
            (Unit::Hour, false) => R::try_new_long_hour_unstable(self, locale, options),
            (Unit::Hour, true) => R::try_new_short_hour_unstable(self, locale, options),
            (Unit::Day, false) => R::try_new_long_day_unstable(self, locale, options),
            (Unit::Day, true) => R::try_new_short_day_unstable(self, locale, options),
            (Unit::Week, false) => R::try_new_long_week_unstable(self, locale, options),
            (Unit::Week, true) => R::try_new_short_week_unstable(self, locale, options),
            (Unit::Month, false) => R::try_new_long_month_unstable(self, locale, options),
            (Unit::Month, true) => R::try_new_short_month_unstable(self, locale, options),
            (Unit::Year, false) => R::try_new_long_year_unstable(self, locale, options),
            (Unit::Year, true) => R::try_new_short_year_unstable(self, locale, options),
        };
        Some(formatter.ok()?.format(n).to_string())
    }

    fn list(&self, locale: &Locale, texts: &[String], kind: ListKind) -> Option<String> {
        let (locale, options) = (locale.into(), ListFormatterOptions::default());
        let formatter = match kind {
            ListKind::And => ListFormatter::try_new_and_unstable(self, locale, options),
            ListKind::Or => ListFormatter::try_new_or_unstable(self, locale, options),
            ListKind::Units => ListFormatter::try_new_unit_unstable(self, locale, options),
            ListKind::ShortUnits => ListFormatter::try_new_unit_unstable(self, locale, options.with_length(ListLength::Short)),
        };
        Some(formatter.ok()?.format(texts.iter()).to_string())
    }

    /// ICU4X's own formatter of units takes a unit only from data that is compiled in, so the
    /// unit's names are read here.
    fn unit(&self, locale: &Locale, n: u64, name: &str, decimal: &DecimalFormatter) -> Option<String> {
        let data_locale = DataLocale::from(&locale.id);
        let id = DataIdentifierBorrowed::for_marker_attributes_and_locale(DataMarkerAttributes::try_from_str(name).ok()?, &data_locale);
        let names: DataResponse<UnitsNamesDurationCoreV1> = self.load(DataRequest { id, ..Default::default() }).ok()?;
        let plural = PluralRules::try_new_cardinal(locale.into()).ok()?;
        let n = Decimal::from(n);
        Some(names.payload.get().get((&n).into(), &plural).interpolate((decimal.format(&n),)).to_string())
    }

    fn clock_separator(&self, locale: &Locale) -> Option<String> {
        let locale = DataLocale::from(&locale.id);
        let request = DataRequest { id: DataIdentifierBorrowed::for_locale(&locale), ..Default::default() };
        let digital: DataResponse<UnitsDurationDigitalV1> = self.load(request).ok()?;
        Some(digital.payload.get().separator.to_string())
    }

    fn percent(&self, locale: &Locale, share: &Decimal) -> Option<String> {
        let formatter = PercentFormatter::try_new_unstable(self, locale.into(), Default::default()).ok()?;
        Some(formatter.format(share).to_string())
    }

    fn currency(&self, locale: &Locale, amount: &Decimal, code: &str) -> Option<String> {
        let currency = CurrencyType::try_from_str(code).ok()?;
        let formatter = CurrencyFormatter::try_new_symbol_unstable(self, locale.into(), currency, Default::default()).ok()?;
        Some(formatter.format_fixed_decimal(amount).to_string())
    }
}
