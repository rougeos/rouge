//! Makes the file that `kit-intl` reads the formats from: how each language and region writes
//! dates, times, relative times, lists, durations, percents and currencies.
//!
//! The data is what ICU4X's crates publish, taken out of them as they are: nothing is downloaded,
//! and nothing of Unicode's is in this repository. The plural rules, the number symbols and the
//! parents of a language are not in the file, since `kit-intl` has them compiled in.

extern crate alloc;

use std::collections::BTreeSet;

use icu_locale_fallback::LocaleFallbacker;
use icu_provider::export::make_exportable_provider;
use icu_provider::prelude::*;
use icu_provider_export::blob_exporter::BlobExporter;
use icu_provider_export::prelude::*;

/// The names by which the published data calls ICU4X's parts.
mod icu {
    pub use icu_calendar as calendar;
    pub use icu_datetime as datetime;
    pub use icu_decimal as decimal;
    pub use icu_experimental as experimental;
    pub use icu_list as list;
    pub use icu_plurals as plurals;
}

/// The published data.
struct Published;

/// What the file holds: the macro that carries each kind of data, and the kind.
macro_rules! published {
    ($($data:ident::$import:ident $kind:ty),+ $(,)?) => {
        const _: () = {
            #[allow(unused_imports)]
            use {icu_calendar_data::*, icu_datetime_data::*, icu_experimental_data::*, icu_list_data::*};
            icu_list_data::make_provider!(Published);
            $($data::$import!(Published, ITER);)+
            icu_calendar_data::impl_calendar_japanese_modern_v1!(Published);
            icu_experimental_data::impl_currency_fractions_v1!(Published);
        };
        make_exportable_provider!(Published, [
            $($kind,)+
            icu::calendar::provider::CalendarJapaneseModernV1,
            icu::experimental::dimension::provider::currency::fractions::CurrencyFractionsV1,
        ]);
    };
}

published!(
    icu_list_data::impl_list_and_v1 icu::list::provider::ListAndV1,
    icu_list_data::impl_list_or_v1 icu::list::provider::ListOrV1,
    icu_list_data::impl_list_unit_v1 icu::list::provider::ListUnitV1,
    icu_calendar_data::impl_calendar_preferred_v1 icu::calendar::provider::CalendarPreferredV1,
    icu_datetime_data::impl_datetime_names_weekday_v1 icu::datetime::provider::names::DatetimeNamesWeekdayV1,
    icu_datetime_data::impl_datetime_names_dayperiod_v1 icu::datetime::provider::names::DatetimeNamesDayperiodV1,
    icu_datetime_data::impl_datetime_patterns_glue_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsGlueV1,
    icu_datetime_data::impl_datetime_patterns_time_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsTimeV1,
    icu_datetime_data::impl_datetime_names_year_buddhist_v1 icu::datetime::provider::names::DatetimeNamesYearBuddhistV1,
    icu_datetime_data::impl_datetime_names_month_buddhist_v1 icu::datetime::provider::names::DatetimeNamesMonthBuddhistV1,
    icu_datetime_data::impl_datetime_patterns_date_buddhist_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateBuddhistV1,
    icu_datetime_data::impl_datetime_names_year_chinese_v1 icu::datetime::provider::names::DatetimeNamesYearChineseV1,
    icu_datetime_data::impl_datetime_names_month_chinese_v1 icu::datetime::provider::names::DatetimeNamesMonthChineseV1,
    icu_datetime_data::impl_datetime_patterns_date_chinese_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateChineseV1,
    icu_datetime_data::impl_datetime_names_year_coptic_v1 icu::datetime::provider::names::DatetimeNamesYearCopticV1,
    icu_datetime_data::impl_datetime_names_month_coptic_v1 icu::datetime::provider::names::DatetimeNamesMonthCopticV1,
    icu_datetime_data::impl_datetime_patterns_date_coptic_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateCopticV1,
    icu_datetime_data::impl_datetime_names_year_dangi_v1 icu::datetime::provider::names::DatetimeNamesYearDangiV1,
    icu_datetime_data::impl_datetime_names_month_dangi_v1 icu::datetime::provider::names::DatetimeNamesMonthDangiV1,
    icu_datetime_data::impl_datetime_patterns_date_dangi_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateDangiV1,
    icu_datetime_data::impl_datetime_names_year_ethiopian_v1 icu::datetime::provider::names::DatetimeNamesYearEthiopianV1,
    icu_datetime_data::impl_datetime_names_month_ethiopian_v1 icu::datetime::provider::names::DatetimeNamesMonthEthiopianV1,
    icu_datetime_data::impl_datetime_patterns_date_ethiopian_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateEthiopianV1,
    icu_datetime_data::impl_datetime_names_year_gregorian_v1 icu::datetime::provider::names::DatetimeNamesYearGregorianV1,
    icu_datetime_data::impl_datetime_names_month_gregorian_v1 icu::datetime::provider::names::DatetimeNamesMonthGregorianV1,
    icu_datetime_data::impl_datetime_patterns_date_gregorian_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateGregorianV1,
    icu_datetime_data::impl_datetime_names_year_hebrew_v1 icu::datetime::provider::names::DatetimeNamesYearHebrewV1,
    icu_datetime_data::impl_datetime_names_month_hebrew_v1 icu::datetime::provider::names::DatetimeNamesMonthHebrewV1,
    icu_datetime_data::impl_datetime_patterns_date_hebrew_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateHebrewV1,
    icu_datetime_data::impl_datetime_names_year_hijri_v1 icu::datetime::provider::names::DatetimeNamesYearHijriV1,
    icu_datetime_data::impl_datetime_names_month_hijri_v1 icu::datetime::provider::names::DatetimeNamesMonthHijriV1,
    icu_datetime_data::impl_datetime_patterns_date_hijri_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateHijriV1,
    icu_datetime_data::impl_datetime_names_year_indian_v1 icu::datetime::provider::names::DatetimeNamesYearIndianV1,
    icu_datetime_data::impl_datetime_names_month_indian_v1 icu::datetime::provider::names::DatetimeNamesMonthIndianV1,
    icu_datetime_data::impl_datetime_patterns_date_indian_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateIndianV1,
    icu_datetime_data::impl_datetime_names_year_japanese_v1 icu::datetime::provider::names::DatetimeNamesYearJapaneseV1,
    icu_datetime_data::impl_datetime_names_month_japanese_v1 icu::datetime::provider::names::DatetimeNamesMonthJapaneseV1,
    icu_datetime_data::impl_datetime_patterns_date_japanese_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateJapaneseV1,
    icu_datetime_data::impl_datetime_names_year_persian_v1 icu::datetime::provider::names::DatetimeNamesYearPersianV1,
    icu_datetime_data::impl_datetime_names_month_persian_v1 icu::datetime::provider::names::DatetimeNamesMonthPersianV1,
    icu_datetime_data::impl_datetime_patterns_date_persian_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDatePersianV1,
    icu_datetime_data::impl_datetime_names_year_roc_v1 icu::datetime::provider::names::DatetimeNamesYearRocV1,
    icu_datetime_data::impl_datetime_names_month_roc_v1 icu::datetime::provider::names::DatetimeNamesMonthRocV1,
    icu_datetime_data::impl_datetime_patterns_date_roc_v1 icu::datetime::provider::semantic_skeletons::DatetimePatternsDateRocV1,
    icu_experimental_data::impl_datetime_relative_second_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeSecondLongV1,
    icu_experimental_data::impl_datetime_relative_second_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeSecondShortV1,
    icu_experimental_data::impl_datetime_relative_minute_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeMinuteLongV1,
    icu_experimental_data::impl_datetime_relative_minute_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeMinuteShortV1,
    icu_experimental_data::impl_datetime_relative_hour_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeHourLongV1,
    icu_experimental_data::impl_datetime_relative_hour_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeHourShortV1,
    icu_experimental_data::impl_datetime_relative_day_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeDayLongV1,
    icu_experimental_data::impl_datetime_relative_day_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeDayShortV1,
    icu_experimental_data::impl_datetime_relative_week_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeWeekLongV1,
    icu_experimental_data::impl_datetime_relative_week_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeWeekShortV1,
    icu_experimental_data::impl_datetime_relative_month_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeMonthLongV1,
    icu_experimental_data::impl_datetime_relative_month_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeMonthShortV1,
    icu_experimental_data::impl_datetime_relative_year_long_v1 icu::experimental::relativetime::provider::DatetimeRelativeYearLongV1,
    icu_experimental_data::impl_datetime_relative_year_short_v1 icu::experimental::relativetime::provider::DatetimeRelativeYearShortV1,
    icu_experimental_data::impl_units_duration_digital_v1 icu::experimental::duration::provider::UnitsDurationDigitalV1,
    icu_experimental_data::impl_units_names_duration_core_v1 icu::experimental::dimension::provider::units::categorized_display_names::UnitsNamesDurationCoreV1,
    icu_experimental_data::impl_decimal_percent_v1 icu::experimental::dimension::provider::percent::DecimalPercentV1,
    icu_experimental_data::impl_currency_essentials_v1 icu::experimental::dimension::provider::currency::essentials::CurrencyEssentialsV1,
    icu_experimental_data::impl_currency_symbols_v1 icu::experimental::dimension::provider::currency::symbols::CurrencySymbolsV1,
    icu_experimental_data::impl_currency_patterns_no_currency_v1 icu::experimental::dimension::provider::currency::no_currency::CurrencyPatternsNoCurrencyV1,
    icu_experimental_data::impl_currency_decimal_symbols_v1 icu::experimental::dimension::provider::currency::symbols::CurrencyDecimalSymbolsV1,
);

/// Two kinds are the same for every language, and the macros that carry them do not say so.
macro_rules! one_for_all_languages {
    ($($kind:ty),+ $(,)?) => {
        $(impl IterableDataProvider<$kind> for Published {
            fn iter_ids(&self) -> Result<BTreeSet<DataIdentifierCow<'static>>, DataError> {
                Ok(BTreeSet::from([DataIdentifierCow::default()]))
            }
        })+
    };
}
one_for_all_languages!(icu::calendar::provider::CalendarJapaneseModernV1, icu::experimental::dimension::provider::currency::fractions::CurrencyFractionsV1);

/// The file's bytes, with the languages named and their regions (`fr`, `zh`) and with English,
/// which texts fall back to; or with every language ICU4X publishes when none is named.
pub fn file(languages: &[&str]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut families = languages.iter().map(|l| Ok(DataLocaleFamily::with_descendants(l.parse()?))).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    families.push(if languages.is_empty() { DataLocaleFamily::FULL } else { DataLocaleFamily::with_descendants("en".parse()?) });
    let mut bytes = Vec::new();
    let driver = ExportDriver::new(families, DeduplicationStrategy::Maximal.into(), LocaleFallbacker::new().static_to_owned());
    driver.export(&Published, BlobExporter::new_with_sink(Box::new(&mut bytes)))?;
    Ok(bytes)
}
