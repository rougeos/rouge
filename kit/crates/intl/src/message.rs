//! The part of Unicode MessageFormat 2 (MF2) that our messages use: parse, and write in the one
//! canonical form that ids are made from. What is and is not supported is listed in
//! `packages/intl/README.md`; this follows `packages/intl/src/messageFormat.ts` rule for rule, and
//! like it is written from the standard's text, not from a library's code (D95).

use std::fmt;

use sha2::{Digest, Sha256};

/// A message, parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    /// `.input {$count :integer}`: the values that are declared, with the function that reads each.
    pub(crate) inputs: Vec<Input>,
    /// The values a `.match` chooses on; empty for a message with no choice.
    pub(crate) selectors: Vec<String>,
    /// The patterns: one with no keys for a message with no choice, else one a variant.
    pub(crate) variants: Vec<Variant>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Input {
    pub name: String,
    pub function: String,
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Variant {
    pub keys: Vec<Key>,
    pub pattern: Vec<PatternPart>,
}

/// A variant's key: a number or a name, or `*`, which takes what no other key does.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Key {
    Literal(String),
    Any,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PatternPart {
    Text(String),
    Expression(Expression),
    Markup(Markup, String),
}

/// `{#link}`, `{/link}` or `{#icon/}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Markup {
    Open,
    Close,
    Standalone,
}

/// A value or a literal, with its function: `{$count :integer}`, `{|text|}`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Expression {
    pub operand: Operand,
    pub function: Option<String>,
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Operand {
    Variable(String),
    Literal(String),
}

/// What a message has that cannot be read, and where: a count of characters from the start.
#[derive(Debug, Clone, PartialEq)]
pub struct SyntaxError {
    pub what: String,
    pub offset: usize,
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at character {})", self.what, self.offset + 1)
    }
}

impl std::error::Error for SyntaxError {}

/// The functions we read, each with its options and what an option may be: any other is an error,
/// so that none is read and ignored. Those under `kit:` are ours, as MF2 asks of custom ones; the
/// others and their options are the standard's.
#[allow(clippy::type_complexity, reason = "a table read where it stands: a function, its options, their values")]
const FUNCTIONS: [(&str, &[(&str, &[&str])]); 12] = [
    ("integer", &[("select", &SELECTS)]),
    ("number", &[("select", &SELECTS)]),
    ("string", &[]),
    ("percent", &[]),
    ("currency", &[("currency", &[])]),
    ("date", &[("fields", &DATE_FIELDS), ("length", &LENGTHS)]),
    ("time", &[("precision", &PRECISIONS)]),
    ("datetime", &[("dateFields", &DATE_FIELDS), ("dateLength", &LENGTHS), ("timePrecision", &PRECISIONS)]),
    ("kit:relative", &[("style", &["long", "short"])]),
    ("kit:list", &[("type", &["and", "or"])]),
    ("kit:duration", &[("style", &["long", "short", "clock"])]),
    ("kit:bytes", &[]),
];
const SELECTS: [&str; 3] = ["plural", "ordinal", "exact"];
const DATE_FIELDS: [&str; 6] = ["year-month-day", "year-month-day-weekday", "month-day", "month-day-weekday", "year-month", "weekday"];
const LENGTHS: [&str; 3] = ["long", "medium", "short"];
const PRECISIONS: [&str; 2] = ["minute", "second"];

/// What is wrong with a function's options, if anything.
fn wrong_option(function: &str, options: &[(String, String)]) -> Option<String> {
    let (_, known) = FUNCTIONS.iter().find(|(name, _)| *name == function)?;
    // A currency is any code of three letters, and there is no default.
    if function == "currency" {
        return match options {
            [(key, code)] if key == "currency" && code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase()) => None,
            _ => Some(":currency takes one option, the currency's code: currency=EUR".to_owned()),
        };
    }
    let (key, value) = options.iter().find(|(key, value)| !known.iter().any(|(k, values)| k == key && values.contains(&value.as_str())))?;
    let reads: Vec<String> = known.iter().map(|(key, values)| format!("{key}={}", values.join("|"))).collect();
    let reads = if reads.is_empty() { "none".to_owned() } else { reads.join(" ") };
    Some(format!("the option {key}={value} of :{function} is not supported (it reads {reads})"))
}

// ------------------------------------------------------------------ ids

/// A message's id: the first 8 characters of base64url(sha256(message, U+001F, context)), over its
/// canonical text (D217). The transform makes the same (`packages/intl/src/transform.mjs`).
pub fn message_id(message: &str, context: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let hash = Sha256::new().chain_update(message).chain_update("\u{1F}").chain_update(context).finalize();
    // 8 characters are the hash's first 48 bits, six at a time.
    let bits = hash[..6].iter().fold(0u64, |n, byte| n << 8 | u64::from(*byte));
    (0..8).map(|i| ALPHABET[(bits >> (42 - 6 * i) & 63) as usize] as char).collect()
}

// ------------------------------------------------------------------ parse

impl Message {
    /// Reads a message; anything outside the supported part is an error that says so.
    pub fn parse(source: &str) -> Result<Message, SyntaxError> {
        let mut p = Parser { source: source.chars().collect(), at: 0 };
        // A message that starts with "." or "{{" (after spaces) is complex; any other is a pattern.
        p.spaces();
        if !p.peek(".") && !p.peek("{{") {
            p.at = 0;
            let pattern = p.pattern(None)?;
            return Ok(Message { inputs: vec![], selectors: vec![], variants: vec![Variant { keys: vec![], pattern }] });
        }
        p.complex()
    }
}

struct Parser {
    source: Vec<char>,
    at: usize,
}

type Parsed<T> = Result<T, SyntaxError>;

impl Parser {
    fn fail<T>(&self, what: impl Into<String>) -> Parsed<T> {
        Err(SyntaxError { what: what.into(), offset: self.at })
    }

    fn here(&self) -> Option<char> {
        self.source.get(self.at).copied()
    }

    fn peek(&self, s: &str) -> bool {
        s.chars().enumerate().all(|(i, c)| self.source.get(self.at + i) == Some(&c))
    }

    fn spaces(&mut self) {
        while self.here().is_some_and(is_space) {
            self.at += 1;
        }
    }

    fn expect(&mut self, s: &str) -> Parsed<()> {
        if !self.peek(s) {
            return self.fail(format!("expected \"{s}\""));
        }
        self.at += s.len();
        Ok(())
    }

    fn take(&mut self, wanted: impl Fn(char) -> bool) -> String {
        let start = self.at;
        while self.here().is_some_and(&wanted) {
            self.at += 1;
        }
        self.source[start..self.at].iter().collect()
    }

    fn name(&mut self) -> Parsed<String> {
        if !self.here().is_some_and(is_name_start) {
            return self.fail("expected a name");
        }
        Ok(self.take(is_name_char))
    }

    /// The character after a backslash, which stands for itself.
    fn escaped(&mut self, known: &str) -> Parsed<char> {
        match self.source.get(self.at + 1) {
            Some(&c @ ('\\' | '{' | '}' | '|')) => {
                self.at += 2;
                Ok(c)
            }
            _ => self.fail(format!("a backslash escapes only {known}")),
        }
    }

    fn quoted(&mut self) -> Parsed<String> {
        self.expect("|")?;
        let mut value = String::new();
        loop {
            match self.here() {
                None => return self.fail("a literal opened with \"|\" is never closed"),
                Some('|') => {
                    self.at += 1;
                    return Ok(value);
                }
                Some('\\') => value.push(self.escaped("\\, |, { and }")?),
                Some(c) => {
                    value.push(c);
                    self.at += 1;
                }
            }
        }
    }

    fn literal(&mut self) -> Parsed<String> {
        if self.peek("|") {
            return self.quoted();
        }
        let start = self.at;
        let value = self.take(|c| is_name_char(c) || c == '+');
        if !(is_number(&value) || value.starts_with(is_name_start)) {
            self.at = start;
            return self.fail("expected a literal: a name, a number or |quoted text|");
        }
        Ok(value)
    }

    fn options(&mut self) -> Parsed<Vec<(String, String)>> {
        let mut out: Vec<(String, String)> = Vec::new();
        loop {
            let before = self.at;
            self.spaces();
            if self.peek("@") {
                return self.fail("attributes (@name) are not supported");
            }
            if self.at == before || self.peek("}") || self.peek("/}") {
                self.at = before;
                return Ok(out);
            }
            let key = self.name()?;
            if out.iter().any(|(k, _)| *k == key) {
                return self.fail(format!("the option {key} is given twice"));
            }
            self.spaces();
            self.expect("=")?;
            self.spaces();
            if self.peek("$") {
                return self.fail("an option whose value is a variable is not supported");
            }
            out.push((key, self.literal()?));
        }
    }

    fn placeholder(&mut self) -> Parsed<PatternPart> {
        self.expect("{")?;
        self.spaces();
        if self.peek("#") || self.peek("/") {
            return self.markup();
        }
        let operand = if self.peek("$") {
            self.at += 1;
            Operand::Variable(self.name()?)
        } else if self.peek(":") {
            return self.fail("a function with no value before it is not supported");
        } else {
            Operand::Literal(self.literal()?)
        };
        let (mut function, mut options) = (None, vec![]);
        let before = self.at;
        self.spaces();
        if self.peek(":") {
            if self.at == before {
                return self.fail("expected a space before the function");
            }
            self.at += 1;
            let mut name = self.name()?;
            if self.peek(":") {
                self.at += 1;
                name = format!("{name}:{}", self.name()?);
            }
            if !FUNCTIONS.iter().any(|(known, _)| *known == name) {
                return self.fail(format!("the function :{name} is not supported"));
            }
            options = self.options()?;
            if let Some(wrong) = wrong_option(&name, &options) {
                return self.fail(wrong);
            }
            function = Some(name);
            self.spaces();
        }
        if self.peek("@") {
            return self.fail("attributes (@name) are not supported");
        }
        self.expect("}")?;
        Ok(PatternPart::Expression(Expression { operand, function, options }))
    }

    fn markup(&mut self) -> Parsed<PatternPart> {
        let is_open = self.peek("#");
        self.at += 1;
        let name = self.name()?;
        if is_open && !self.options()?.is_empty() {
            return self.fail("options on markup are not supported");
        }
        self.spaces();
        if is_open && self.peek("/}") {
            self.at += 2;
            return Ok(PatternPart::Markup(Markup::Standalone, name));
        }
        self.expect("}")?;
        Ok(PatternPart::Markup(if is_open { Markup::Open } else { Markup::Close }, name))
    }

    fn pattern(&mut self, until: Option<&str>) -> Parsed<Vec<PatternPart>> {
        let mut parts = Vec::new();
        let mut text = String::new();
        while let Some(c) = self.here() {
            if until.is_some_and(|u| self.peek(u)) {
                break;
            }
            match c {
                '\\' => text.push(self.escaped("\\, {, } and |")?),
                '{' => {
                    if !text.is_empty() {
                        parts.push(PatternPart::Text(std::mem::take(&mut text)));
                    }
                    parts.push(self.placeholder()?);
                }
                '}' => return self.fail("a \"}\" in text is written \"\\}\""),
                c => {
                    text.push(c);
                    self.at += 1;
                }
            }
        }
        if let Some(u) = until {
            self.expect(u)?;
        }
        if !text.is_empty() {
            parts.push(PatternPart::Text(text));
        }
        self.check_markup(&parts)?;
        Ok(parts)
    }

    /// Tags open and close in order; one left open is an error here, though MF2 allows it.
    fn check_markup(&self, parts: &[PatternPart]) -> Parsed<()> {
        let mut open: Vec<&str> = Vec::new();
        for part in parts {
            match part {
                PatternPart::Markup(Markup::Open, name) => open.push(name),
                PatternPart::Markup(Markup::Close, name) if open.pop() != Some(name) => {
                    return self.fail(format!("{{/{name}}} closes a tag that is not open"));
                }
                _ => {}
            }
        }
        match open.last() {
            Some(name) => self.fail(format!("{{#{name}}} is opened and never closed")),
            None => Ok(()),
        }
    }

    fn quoted_pattern(&mut self) -> Parsed<Vec<PatternPart>> {
        self.expect("{{")?;
        self.pattern(Some("}}"))
    }

    fn complex(&mut self) -> Parsed<Message> {
        let mut inputs: Vec<Input> = Vec::new();
        while self.peek(".input") {
            self.at += ".input".len();
            self.spaces();
            let start = self.at;
            let part = self.placeholder()?;
            let after = std::mem::replace(&mut self.at, start);
            let PatternPart::Expression(Expression { operand: Operand::Variable(name), function: Some(function), options }) = part else {
                return self.fail(".input declares a value with its function: .input {$name :function}");
            };
            if inputs.iter().any(|i| i.name == name) {
                return self.fail(format!("${name} is declared twice"));
            }
            self.at = after;
            inputs.push(Input { name, function, options });
            self.spaces();
        }
        if self.peek(".local") {
            return self.fail(".local is not supported");
        }
        if self.peek("{{") {
            let pattern = self.quoted_pattern()?;
            self.spaces();
            if self.here().is_some() {
                return self.fail("nothing may follow the message's pattern");
            }
            return Ok(Message { inputs, selectors: vec![], variants: vec![Variant { keys: vec![], pattern }] });
        }
        self.expect(".match")?;
        let selectors = self.selectors(&inputs)?;
        let mut variants = Vec::new();
        self.spaces();
        while self.here().is_some() {
            let keys = self.keys()?;
            if keys.len() != selectors.len() {
                return self.fail(format!("a variant has {} keys for {} selectors", keys.len(), selectors.len()));
            }
            variants.push(Variant { keys, pattern: self.quoted_pattern()? });
            self.spaces();
        }
        if !variants.iter().any(|v| v.keys.iter().all(|k| *k == Key::Any)) {
            return self.fail("a .match needs a variant whose keys are all *");
        }
        Ok(Message { inputs, selectors, variants })
    }

    fn selectors(&mut self, inputs: &[Input]) -> Parsed<Vec<String>> {
        let mut selectors = Vec::new();
        loop {
            let before = self.at;
            self.spaces();
            if !self.peek("$") {
                self.at = before;
                break;
            }
            if self.at == before {
                return self.fail("expected a space before the selector");
            }
            self.at += 1;
            let name = self.name()?;
            let Some(input) = inputs.iter().find(|i| i.name == name) else {
                return self.fail(format!("${name} is chosen on without a function: declare it with .input {{${name} :function}}"));
            };
            if !["integer", "number", "string"].contains(&input.function.as_str()) {
                return self.fail(format!("${name} is chosen on with :{}: only :integer, :number and :string choose", input.function));
            }
            selectors.push(name);
        }
        if selectors.is_empty() {
            return self.fail(".match names at least one value");
        }
        Ok(selectors)
    }

    fn keys(&mut self) -> Parsed<Vec<Key>> {
        let mut keys = Vec::new();
        while !self.peek("{{") {
            if !keys.is_empty() && !is_space(self.source[self.at - 1]) {
                return self.fail("keys are separated by spaces");
            }
            if self.peek("*") {
                self.at += 1;
                keys.push(Key::Any);
            } else {
                keys.push(Key::Literal(self.literal()?));
            }
            self.spaces();
        }
        Ok(keys)
    }
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{3000}')
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')
}

/// MF2's number: `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?`.
pub(crate) fn is_number(s: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let s = s.strip_prefix('-').unwrap_or(s);
    let (s, exponent) = s.split_once(['e', 'E']).map_or((s, None), |(s, e)| (s, Some(e)));
    let (whole, fraction) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction.is_none_or(digits)
        && exponent.is_none_or(|e| digits(e.strip_prefix(['-', '+']).unwrap_or(e)))
}

// ------------------------------------------------------------------ write

/// The canonical text: what ids are made from. A plain pattern as it is (quoted `{{…}}` only when
/// it would read as complex); a choice as `.input` lines, a `.match` line and a line a variant.
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in &self.inputs {
            writeln!(f, ".input {{${} :{}{}}}", i.name, i.function, written_options(&i.options))?;
        }
        if self.selectors.is_empty() {
            let text = written_pattern(&self.variants[0].pattern);
            let is_complex = !self.inputs.is_empty() || text.starts_with(is_space) || text.starts_with('.') || text.starts_with("{{");
            return if is_complex { write!(f, "{{{{{text}}}}}") } else { f.write_str(&text) };
        }
        write!(f, ".match")?;
        for s in &self.selectors {
            write!(f, " ${s}")?;
        }
        for v in &self.variants {
            writeln!(f)?;
            for k in &v.keys {
                match k {
                    Key::Any => f.write_str("* ")?,
                    Key::Literal(l) => write!(f, "{} ", written_literal(l))?,
                }
            }
            write!(f, "{{{{{}}}}}", written_pattern(&v.pattern))?;
        }
        Ok(())
    }
}

fn written_pattern(parts: &[PatternPart]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            PatternPart::Text(text) => escape(&mut out, text, &['\\', '{', '}']),
            PatternPart::Markup(Markup::Open, name) => out += &format!("{{#{name}}}"),
            PatternPart::Markup(Markup::Close, name) => out += &format!("{{/{name}}}"),
            PatternPart::Markup(Markup::Standalone, name) => out += &format!("{{#{name}/}}"),
            PatternPart::Expression(e) => {
                out.push('{');
                match &e.operand {
                    Operand::Variable(name) => out += &format!("${name}"),
                    Operand::Literal(value) => out += &written_literal(value),
                }
                if let Some(function) = &e.function {
                    out += &format!(" :{function}{}", written_options(&e.options));
                }
                out.push('}');
            }
        }
    }
    out
}

fn written_options(options: &[(String, String)]) -> String {
    options.iter().map(|(k, v)| format!(" {k}={}", written_literal(v))).collect()
}

fn written_literal(s: &str) -> String {
    if is_number(s) || (s.starts_with(is_name_start) && s.chars().all(is_name_char)) {
        return s.to_owned();
    }
    let mut out = String::from("|");
    escape(&mut out, s, &['\\', '|']);
    out + "|"
}

fn escape(out: &mut String, text: &str, special: &[char]) {
    for c in text.chars() {
        if special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
}
