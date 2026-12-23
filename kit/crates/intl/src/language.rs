//! What is particular to a language: its plural rules, how it writes a number, its direction, and
//! the languages it falls back to. This module and `data.rs` are those that know ICU4X. The data used here
//! is ICU4X's own, compiled in (17 KB for every language), so that a program writes a plural with
//! no file on disk.

use std::collections::HashMap;

use fixed_decimal::{Decimal, SignedRoundingMode, UnsignedRoundingMode};
use icu_decimal::DecimalFormatter;
use icu_locale_core::{DataLocale, Locale};
use icu_locale_fallback::LocaleFallbacker;
use icu_plurals::{PluralCategory, PluralRules};

use crate::formats::Formats;

/// The most digits a number shows after the point, as the platform's `Intl` has it.
const FRACTION_DIGITS: i16 = 3;

/// A language's rules, as formatting needs them.
pub(crate) struct Rules {
    cardinal: PluralRules,
    ordinal: PluralRules,
    decimal: DecimalFormatter,
    pub is_right_to_left: bool,
    /// Dates, lists and the rest. Without their data they are in their plain form.
    pub formats: Formats,
    /// This crate's own messages in the language, by their ids; those it lacks are in English.
    pub own: HashMap<String, String>,
}

impl Rules {
    /// The rules of messages written in `language`, with numbers as `formats` writes them. A tag
    /// that is not a language's is taken as English.
    ///
    /// They have no data for the formats and none of the crate's messages: a caller sets those.
    pub fn new(language: &str, formats: &str) -> Rules {
        let locale = |tag| parsed(tag).unwrap_or(icu_locale_core::locale!("en"));
        let (language, formats) = (locale(language), locale(formats));
        const HAS_ALL: &str = "ICU4X's data has a fallback for every language";
        Rules {
            cardinal: PluralRules::try_new_cardinal((&language).into()).expect(HAS_ALL),
            ordinal: PluralRules::try_new_ordinal((&language).into()).expect(HAS_ALL),
            decimal: DecimalFormatter::try_new((&formats).into(), Default::default()).expect(HAS_ALL),
            is_right_to_left: writes_right_to_left(&language),
            formats: Formats::new(&language, &formats),
            own: HashMap::new(),
        }
    }

    pub fn english() -> Rules {
        Rules::new("en", "en")
    }

    pub fn cardinal(&self, n: f64) -> &'static str {
        category(&self.cardinal, n)
    }

    pub fn ordinal(&self, n: f64) -> &'static str {
        category(&self.ordinal, n)
    }

    /// The number as the language writes it, rounded half away from zero to a whole number or to
    /// three digits after the point.
    pub fn number(&self, n: f64, is_whole: bool) -> String {
        match rounded(n, if is_whole { 0 } else { FRACTION_DIGITS }) {
            Some(n) => self.decimal.format(&n).to_string(),
            None if n.is_nan() => "NaN".to_owned(),
            None if n < 0.0 => "-∞".to_owned(),
            None => "∞".to_owned(),
        }
    }
}

fn category(rules: &PluralRules, n: f64) -> &'static str {
    let Some(n) = rounded(n, FRACTION_DIGITS) else { return "other" };
    match rules.category_for(&n) {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

/// The digits of a number, no more than `fraction` after the point; none when it is not finite.
fn rounded(n: f64, fraction: i16) -> Option<Decimal> {
    let mut digits = digits(n)?;
    round(&mut digits, fraction);
    Some(digits)
}

/// The digits of a number's shortest text, as every implementation of `Intl` takes them: 1.0005 is
/// rounded as written, not as the slightly smaller number that is stored. None when it is not finite.
pub(crate) fn digits(n: f64) -> Option<Decimal> {
    n.is_finite().then(|| Decimal::try_from_str(&n.to_string()).ok())?
}

/// Rounds half away from zero, to no more than `fraction` digits after the point.
pub(crate) fn round(digits: &mut Decimal, fraction: i16) {
    digits.round_with_mode(-fraction, SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand));
    digits.absolute.trim_start();
    digits.absolute.trim_end();
}

/// Whether a language is written from right to left: `ar`, `ur-PK`, `pa-Arab`.
pub fn is_right_to_left(language: &str) -> bool {
    parsed(language).is_some_and(|l| writes_right_to_left(&l))
}

fn writes_right_to_left(locale: &Locale) -> bool {
    match locale.id.script {
        Some(script) => ["Adlm", "Arab", "Hebr", "Mand", "Nkoo", "Rohg", "Samr", "Syrc", "Thaa"].contains(&script.as_str()),
        None => {
            let of_right_to_left_scripts = ["ar", "arc", "ckb", "dv", "fa", "he", "ks", "lrc", "mzn", "nqo", "pnb", "ps", "sd", "sdh", "skr", "syr", "ug", "ur", "yi"];
            of_right_to_left_scripts.contains(&locale.id.language.as_str())
        }
    }
}

/// The language and those it falls back to, from the nearest, each as a tag: `fr-CA`, `fr`;
/// `zh-TW`, `zh-Hant`; `es-MX`, `es-419`, `es`. Nothing for a tag that is not a language's.
pub(crate) fn with_parents(language: &str) -> Vec<String> {
    let Some(locale) = parsed(language) else { return vec![] };
    let mut out = vec![locale.id.to_string()];
    let mut parents = LocaleFallbacker::new().for_config(Default::default()).fallback_for(DataLocale::from(&locale.id));
    while !parents.get().is_unknown() {
        let tag = parents.get().to_string();
        if !out.contains(&tag) {
            out.push(tag);
        }
        parents.step();
    }
    out
}

/// A tag as BCP 47 writes it, with its extensions (`ar-u-nu-latn`: Arabic with Latin digits).
fn parsed(tag: &str) -> Option<Locale> {
    Locale::try_from_str(tag).ok().filter(|l| !l.id.language.is_unknown())
}
