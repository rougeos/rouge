//! A message with its values and a language's rules, made text: the pattern is chosen as MF2
//! chooses it, and the values are put in as plain text (kit/docs/proposals/localization.md, 9.4).
//!
//! **A value is inert.** It is never read as a message or a tag. The characters that open or
//! close a direction are taken out of it, and where right-to-left text is involved it stands in an
//! isolate, so that a name another program or a person chose cannot reorder the text around it.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::language::Rules;
use crate::message::{is_number, message_id, Expression, Input, Key, Markup, Message, Operand, PatternPart, Variant};
use crate::msg::{text_of, Value};

/// A piece of a formatted message: text, or the tags around parts of it.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    Markup(Markup, String),
}

type Values = BTreeMap<String, Value>;

/// The message in parts. A value that is missing shows as `{$name}`, as MF2's fallback has it, and
/// a choice on it takes the `*` variant.
pub(crate) fn format(message: &Message, values: &Values, rules: &Rules) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for part in &choose(message, values, rules).pattern {
        let text = match part {
            PatternPart::Markup(markup, name) => {
                out.push(Part::Markup(*markup, name.clone()));
                continue;
            }
            PatternPart::Text(text) => Cow::from(text),
            PatternPart::Expression(e) => expression(e, message, values, rules),
        };
        match out.last_mut() {
            Some(Part::Text(last)) => last.push_str(&text),
            _ if !text.is_empty() => out.push(Part::Text(text.into_owned())),
            _ => {}
        }
    }
    out
}

fn input<'a>(message: &'a Message, name: &str) -> Option<&'a Input> {
    message.inputs.iter().find(|i| i.name == name)
}

fn expression<'a>(e: &'a Expression, message: &Message, values: &Values, rules: &Rules) -> Cow<'a, str> {
    let name = match &e.operand {
        Operand::Literal(text) => return text.into(),
        Operand::Variable(name) => name,
    };
    let (function, options) = match (&e.function, input(message, name)) {
        (Some(function), _) => (function.as_str(), &e.options),
        (None, Some(input)) => (input.function.as_str(), &input.options),
        (None, None) => ("", &e.options),
    };
    let option = |name: &str| options.iter().find(|(key, _)| key == name).map_or("", |(_, value)| value.as_str());
    match values.get(name) {
        None => format!("{{${name}}}").into(),
        // Each text of a list is a value: inert by itself, so that it cannot reorder the others.
        Some(Value::List(texts)) if function != "string" => {
            let texts: Vec<String> = texts.iter().map(|text| inert(text, rules.is_right_to_left)).collect();
            rules.formats.list(&texts, option("type") == "or").into()
        }
        Some(value) => inert(&written(value, function, option, rules), rules.is_right_to_left).into(),
    }
}

/// A value as its function writes it. A function that is not for the value's kind is passed over.
fn written<'a>(value: &Value, function: &str, option: impl Fn(&str) -> &'a str, rules: &Rules) -> String {
    let formats = &rules.formats;
    match (value, function) {
        (_, "string") | (Value::Text(_) | Value::List(_), _) => value.as_text().into_owned(),
        (Value::Number(n), "percent") => formats.percent(*n),
        (Value::Number(n), "currency") => formats.currency(*n, option("currency")),
        (Value::Number(n), "kit:duration") => formats.duration(*n, option("style")),
        (Value::Number(n), "kit:bytes") => bytes(*n, rules),
        (Value::Number(n), _) => rules.number(*n, function == "integer"),
        (Value::Time(ms), "date") => formats.date_time(*ms, Some((option("fields"), option("length"))), None),
        (Value::Time(ms), "time") => formats.date_time(*ms, None, Some(option("precision"))),
        (Value::Time(ms), "kit:relative") => formats.relative(*ms, option("style") == "short"),
        (Value::Time(ms), _) => formats.date_time(*ms, Some((option("dateFields"), option("dateLength"))), Some(option("timePrecision"))),
    }
}

/// The size of a file, by thousands: "980 bytes", "1.2 KB", "34 MB". ICU4X has no such units, so
/// they are messages of this crate's own domain, `kit-intl`.
fn bytes(n: f64, rules: &Rules) -> String {
    const SIZES: [&str; 6] = [
        ".input {$count :integer}\n.match $count\none {{{$count} byte}}\n* {{{$count} bytes}}",
        "{$count} KB",
        "{$count} MB",
        "{$count} GB",
        "{$count} TB",
        "{$count} PB",
    ];
    // What is shown decides the unit: 999,600 bytes are 1 MB, not 1,000 KB.
    let shown = |n: f64, unit: usize| if unit == 0 || n >= 9.95 { n.round() } else { (n * 10.0).round() / 10.0 };
    let (mut n, mut unit) = (n, 0);
    while shown(n, unit) >= 1000.0 && unit < SIZES.len() - 1 {
        (n, unit) = (n / 1000.0, unit + 1);
    }
    let english = Message::parse(SIZES[unit]).expect("a message of this crate");
    let translated = rules.own.get(&message_id(&english.to_string(), "")).and_then(|text| Message::parse(text).ok());
    let values = Values::from([("count".to_owned(), Value::Number(shown(n, unit)))]);
    text_of(&format(&translated.unwrap_or(english), &values, rules))
}

/// MF2's selection: for each selector, the keys that match in order of preference (an exact value
/// before a plural category); of the variants whose keys all match or are `*`, the best by the
/// first selector, ties broken by the next.
fn choose<'a>(message: &'a Message, values: &Values, rules: &Rules) -> &'a Variant {
    let preferred: Vec<Vec<&str>> = message.selectors.iter().map(|s| preferred_keys(message, s, values.get(s), rules)).collect();
    let rank = |v: &Variant| -> Option<Vec<usize>> {
        let ranks = v.keys.iter().zip(&preferred).map(|(key, preferred)| match key {
            Key::Any => Some(preferred.len()),
            Key::Literal(key) => preferred.iter().position(|p| p == key),
        });
        ranks.collect()
    };
    let ranked = message.variants.iter().filter_map(|v| Some((rank(v)?, v)));
    // The parser has made sure of a variant that takes everything.
    ranked.min_by(|a, b| a.0.cmp(&b.0)).map_or(&message.variants[0], |(_, v)| v)
}

fn preferred_keys<'a>(message: &'a Message, selector: &str, value: Option<&'a Value>, rules: &Rules) -> Vec<&'a str> {
    let (Some(input), Some(value)) = (input(message, selector), value) else { return vec![] };
    let literals = || {
        message.variants.iter().flat_map(|v| &v.keys).filter_map(|k| match k {
            Key::Literal(key) => Some(key.as_str()),
            Key::Any => None,
        })
    };
    if input.function == "string" {
        let text = value.as_text();
        return literals().find(|key| *key == text).into_iter().collect();
    }
    let given = match value {
        Value::Number(n) => *n,
        // A text is a number when it is written as one.
        Value::Text(text) if is_number(text) => text.parse().unwrap_or(f64::NAN),
        Value::Text(_) | Value::List(_) | Value::Time(_) => f64::NAN,
    };
    if given.is_nan() {
        return vec![];
    }
    // `:integer` chooses on the number it shows, rounded half away from zero as it is formatted.
    let n = if input.function == "integer" { given.round() } else { given };
    let mut keys: Vec<&str> = literals().filter(|key| is_number(key) && key.parse::<f64>() == Ok(n)).collect();
    match input.options.iter().find(|(name, _)| name == "select").map(|(_, value)| value.as_str()) {
        Some("exact") => {}
        Some("ordinal") => keys.push(rules.ordinal(n)),
        _ => keys.push(rules.cardinal(n)),
    }
    keys
}

// ------------------------------------------------------------------ values are inert

/// Whether a character is of right-to-left text: the ranges Unicode keeps for right-to-left
/// scripts, and the right-to-left mark.
fn is_right_to_left_character(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8FF}' | '\u{200F}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFE}' | '\u{10800}'..='\u{10FFF}' | '\u{1E800}'..='\u{1EFFF}')
}

/// The characters that open or close a direction: embeddings, overrides and isolates. The marks,
/// which only stand for a letter of their direction, stay.
fn is_direction_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// The characters that end a paragraph, and with it every isolate that is open.
fn ends_paragraph(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{1C}'..='\u{1E}' | '\u{85}' | '\u{2029}')
}

fn inert(value: &str, is_message_right_to_left: bool) -> String {
    let value = value.replace(is_direction_control, "");
    if !is_message_right_to_left && !value.contains(is_right_to_left_character) {
        return value;
    }
    // Each line stands in an isolate of its own, since the end of a line ends the isolate.
    let mut out = String::with_capacity(value.len() + 6);
    for line in value.split_inclusive(ends_paragraph) {
        let text = line.trim_end_matches(ends_paragraph);
        if !text.is_empty() {
            out.extend(["\u{2068}", text, "\u{2069}"]);
        }
        out.push_str(&line[text.len()..]);
    }
    out
}
