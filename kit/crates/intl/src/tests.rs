use std::collections::BTreeMap;

use serde::Deserialize;

use crate::format::{format, Part};
use crate::formats::{from_iso, to_iso};
use crate::language::{with_parents, Rules};
use crate::message::is_number;
use crate::{is_right_to_left, message_id, Markup, Message, Msg, Value};

/// The cases that the TypeScript package runs too (`packages/intl/test/cases.test.mjs`).
#[derive(Deserialize)]
struct Cases {
    written: Vec<Written>,
    errors: Vec<Error>,
    texts: Vec<Texts>,
}

#[derive(Deserialize)]
struct Written {
    message: String,
    written: Option<String>,
    #[serde(default)]
    context: String,
    id: String,
}

#[derive(Deserialize)]
struct Error {
    message: String,
    error: String,
}

#[derive(Deserialize)]
struct Texts {
    language: String,
    message: String,
    cases: Vec<Text>,
}

#[derive(Deserialize)]
struct Text {
    values: BTreeMap<String, Value>,
    text: String,
}

fn cases() -> Cases {
    serde_json::from_str(include_str!("../tests/cases.json")).unwrap()
}

fn shown(parts: &[Part]) -> String {
    let shown = parts.iter().map(|p| match p {
        Part::Text(text) => text.clone(),
        Part::Markup(Markup::Open, name) => format!("<open {name}>"),
        Part::Markup(Markup::Close, name) => format!("<close {name}>"),
        Part::Markup(Markup::Standalone, name) => format!("<standalone {name}>"),
    });
    shown.collect()
}

#[test]
fn the_canonical_text_and_the_id() {
    for c in cases().written {
        let text = Message::parse(&c.message).unwrap().to_string();
        assert_eq!(text, c.written.unwrap_or(c.message));
        assert_eq!(message_id(&text, &c.context), c.id, "{text}");
    }
}

#[test]
fn what_is_not_supported_and_where() {
    for c in cases().errors {
        assert_eq!(Message::parse(&c.message).unwrap_err().to_string(), c.error, "{}", c.message);
    }
}

#[test]
fn the_texts_in_each_language() {
    for t in cases().texts {
        let message = Message::parse(&t.message).unwrap();
        let rules = Rules::new(&t.language, &t.language);
        for c in t.cases {
            assert_eq!(shown(&format(&message, &c.values, &rules)), c.text, "{}: {} {:?}", t.language, t.message, c.values);
        }
    }
}

#[test]
fn numbers_that_json_cannot_hold() {
    let rules = Rules::new("en", "en");
    let shown = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0].map(|n| rules.number(n, false));
    assert_eq!(shown, ["NaN", "∞", "-∞", "-0"]);
    assert_eq!(rules.number(f64::MAX, true).len(), 309 + 102);
    let message = Message::parse(".input {$n :number}\n.match $n\none {{one}}\n* {{other}}").unwrap();
    for n in [f64::NAN, f64::INFINITY] {
        assert_eq!(shown_with(&message, n), "other");
    }
}

fn shown_with(message: &Message, n: f64) -> String {
    shown(&format(message, &BTreeMap::from([("n".to_owned(), n.into())]), &Rules::new("en", "en")))
}

#[test]
fn a_number_as_a_message_writes_it() {
    for yes in ["0", "-1", "10", "1.50", "1e3", "-0.5E-7", "2e+9"] {
        assert!(is_number(yes), "{yes}");
    }
    for no in ["", "-", "01", ".5", "5.", "+1", "1e", "1e+", "e3", "1.2.3", "0x1", "one", "Infinity"] {
        assert!(!is_number(no), "{no}");
    }
}

#[test]
fn a_message_crosses_as_its_id_and_values() {
    let msg = Msg::english("accounts", "{$name} is signed out").with("name", "Ada").with("count", 3u64).with("share", 0.5);
    let sent = serde_json::to_string(&msg).unwrap();
    assert_eq!(sent, r#"{"domain":"accounts","id":"tAGttTWJ","args":{"count":3,"name":"Ada","share":0.5}}"#);
    let received: Msg = serde_json::from_str(&sent).unwrap();
    assert_eq!((received.domain(), received.id()), ("accounts", "tAGttTWJ"));
    assert_eq!(serde_json::to_string(&received).unwrap(), sent);
    assert_eq!(received.in_english(), "accounts/tAGttTWJ");
    assert_eq!(serde_json::to_string(&Msg::english("a", "Open")).unwrap(), r#"{"domain":"a","id":"1TNIigcr"}"#);
}

#[test]
fn a_value_of_a_kind_this_version_does_not_know_is_missing() {
    let sent = r#"{"domain":"a","id":"b","args":{"when":{"time":"tomorrow"},"who":["Ada",3],"is":true,"n":null,"name":"Ada"},"later":1}"#;
    let received: Msg = serde_json::from_str(sent).unwrap();
    let parts = received.parts("{$when}, {$who}, {$is}, {$n}, {$name}", &Rules::new("en", "en")).unwrap();
    assert_eq!(shown(&parts), "{$when}, {$who}, {$is}, {$n}, Ada");
}

/// The functions that the TypeScript package does not read yet, which `cases.json` has not.
#[test]
fn a_format_has_the_options_it_reads_and_no_other() {
    let refused = |message: &str| Message::parse(message).unwrap_err().what;
    assert_eq!(refused("{$when :date length=full}"), "the option length=full of :date is not supported (it reads fields=year-month-day|year-month-day-weekday|month-day|month-day-weekday|year-month|weekday length=long|medium|short)");
    assert_eq!(refused("{$when :relative}"), "the function :relative is not supported");
    assert_eq!(refused("{$when :kit:date}"), "the function :kit:date is not supported");
    assert_eq!(refused("{$price :currency}"), ":currency takes one option, the currency's code: currency=EUR");
    assert_eq!(refused("{$price :currency currency=eur}"), ":currency takes one option, the currency's code: currency=EUR");
    assert_eq!(refused(".input {$when :date}\n.match $when\n* {{a}}"), "$when is chosen on with :date: only :integer, :number and :string choose");
    let written = "{$when :kit:relative style=short} {$price :currency currency=EUR}";
    assert_eq!(Message::parse("{ $when  :kit:relative style = |short| } {$price :currency currency=EUR}").unwrap().to_string(), written);
}

#[test]
fn a_time_is_read_as_it_is_written() {
    for (ms, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (1_797_602_700_000, "2026-12-18T14:05:00Z"),
        (951_782_399_999, "2000-02-28T23:59:59.999Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (-62_167_219_200_000, "0000-01-01T00:00:00Z"),
    ] {
        assert_eq!((to_iso(ms).as_str(), from_iso(text)), (text, Some(ms)));
    }
    assert_eq!(from_iso("2026-12-18T14:05:00.5Z"), Some(1_797_602_700_500));
    assert_eq!(from_iso("2026-12-18T14:05:00.123456789Z"), Some(1_797_602_700_123));
    let not_one = [
        "", "2026-12-18", "2026-12-18T14:05:00", "2026-12-18T14:05Z", "2026-12-18 14:05:00Z", "2026-02-30T14:05:00Z", "2026-13-01T14:05:00Z",
        "2026-12-18T24:05:00Z", "2026-12-18T14:60:00Z", "2026-12-18T14:05:60Z", "2026-12-18T14:05:00.Z", "2026-12-18T14:05:00.1234567890Z",
        "2026-12-18T14:05:00.aaéZ", "2026-12-18T14:05:00+01:00", "+026-12-18T14:05:00Z", "é26-12-18T14:05:00Z", "2026-12-18T14:05:é0Z",
    ];
    for text in not_one {
        assert_eq!(from_iso(text), None, "{text}");
    }
}

#[test]
fn a_context_tells_two_equal_texts_apart() {
    assert_eq!(Msg::english("a", "Open").id(), "1TNIigcr");
    assert_eq!(Msg::in_context("a", "verb", "Open").id(), "xqK4nAEB");
    assert_eq!(Msg::english("a", "{ $name }").id(), Msg::english("a", "{$name}").id(), "the id is of the canonical text");
}

#[test]
fn the_languages_a_language_falls_back_to() {
    assert_eq!(with_parents("fr-CH"), ["fr-CH", "fr"]);
    assert_eq!(with_parents("en"), ["en"]);
    assert_eq!(with_parents("en-GB"), ["en-GB", "en-001", "en"]);
    assert_eq!(with_parents("es-MX"), ["es-MX", "es-419", "es"]);
    assert_eq!(with_parents("zh-TW"), ["zh-TW", "zh-Hant"]);
    assert_eq!(with_parents("zh-Hans-CN"), ["zh-Hans-CN", "zh-CN", "zh"]);
    assert_eq!(with_parents("ar-u-nu-latn"), ["ar"]);
    for not_a_language in ["", "und", "C", "POSIX", "fr_CH.UTF-8", "../en"] {
        assert_eq!(with_parents(not_a_language), [""; 0], "{not_a_language}");
    }
}

#[test]
fn the_direction_of_a_language() {
    for yes in ["ar", "ar-EG", "he", "fa-AF", "ur", "pa-Arab-PK", "uz-Arab"] {
        assert!(is_right_to_left(yes), "{yes}");
    }
    for no in ["en", "fr-CH", "ja", "pa", "ar-Latn", "az", "not a language"] {
        assert!(!is_right_to_left(no), "{no}");
    }
}

// ------------------------------------------------------------------ Unicode's own cases

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Suite {
    #[serde(default)]
    default_test_properties: serde_json::Map<String, serde_json::Value>,
    tests: Vec<serde_json::Map<String, serde_json::Value>>,
}

/// MF2's conformance files. They are Unicode's and not in this repository, and no run fetches
/// them: `tests/conformance.sh` does, by hand, and prints what this finds. It says how each case
/// went, and fails on none: what we refuse is by choice.
#[test]
#[ignore = "needs Unicode's files: run tests/conformance.sh"]
fn unicode_s_own_cases() {
    let folder = std::path::PathBuf::from(std::env::var_os("KIT_MF2_TESTS").expect("KIT_MF2_TESTS names the folder of Unicode's files"));
    let mut files: Vec<_> = [folder.clone(), folder.join("functions")].iter().flat_map(|f| std::fs::read_dir(f).unwrap()).map(|f| f.unwrap().path()).collect();
    files.sort();
    let mut refused = BTreeMap::<String, usize>::new();
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "json")) {
        let suite: Suite = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let (mut same, mut not_read) = (0, 0);
        let mut other = Vec::new();
        for test in &suite.tests {
            let property = |name: &str| test.get(name).or_else(|| suite.default_test_properties.get(name));
            let text = |name: &str| property(name).and_then(|v| v.as_str());
            let source = text("src").unwrap();
            let errors = property("expErrors").map(|e| e.to_string()).unwrap_or_default();
            let is_refused_by_all = ["syntax-error", "duplicate-", "missing-", "variant-key-mismatch", "true"].iter().any(|e| errors.contains(e));
            let message = match Message::parse(source) {
                Err(_) if is_refused_by_all => {
                    same += 1;
                    continue;
                }
                Err(e) => {
                    not_read += 1;
                    *refused.entry(e.what).or_default() += 1;
                    continue;
                }
                Ok(_) if is_refused_by_all => {
                    other.push(format!("{source:?}: read, though it is an error: {errors}"));
                    continue;
                }
                Ok(message) => message,
            };
            let mut values = BTreeMap::new();
            for param in property("params").and_then(|p| p.as_array()).into_iter().flatten() {
                if let Ok(value) = serde_json::from_value::<Value>(param["value"].clone()) {
                    values.insert(param["name"].as_str().unwrap().to_owned(), value);
                }
            }
            let language = text("locale").unwrap_or("en-US");
            let parts = format(&message, &values, &Rules::new(language, language));
            let ours: String = parts.iter().filter_map(|p| if let Part::Text(t) = p { Some(t.as_str()) } else { None }).collect();
            match text("exp") {
                Some(expected) if expected != ours => other.push(format!("{source:?} {values:?}: {ours:?}, not {expected:?}")),
                _ => same += 1,
            }
        }
        println!("{}: {} cases, {same} the same, {not_read} we do not read, {} other", file.file_name().unwrap().display(), suite.tests.len(), other.len());
        for case in other {
            println!("  {case}");
        }
    }
    println!("what we do not read:");
    for (what, count) in refused {
        println!("  {count} {what}");
    }
}
