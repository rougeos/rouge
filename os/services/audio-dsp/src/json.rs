// SPDX-License-Identifier: MIT
//! Minimal RFC 8259 JSON parser (zero deps, depth limit, no duplicate keys).
//!
//! dB ceiling/threshold fields use zero-float exact integer `cdB` parsing
//! (`parse_cdb_decimal`); acoustic EQ filter parameters use strict finite
//! decimal parsing (`parse_decimal_f64`) that rejects scientific notation,
//! leading `+`, and non-finite tokens.

use std::fmt;

const MAX_DEPTH: usize = 32;
const MAX_NUM_LEN: usize = 64;
const MAX_ABS_DB: i64 = 1_000;
const MAX_DECIMAL_FRAC_DIGITS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JSON error at byte {}: {}", self.offset, self.message)
    }
}
impl std::error::Error for JsonError {}

/// Parse an exact decimal dB token into integer `cdB` (0.01 dB).
/// Rejects scientific notation, > 2 fractional digits, `+`, non-numbers, and overflow.
pub fn parse_cdb_decimal(raw: &str) -> Result<i32, String> {
    if raw.is_empty() || raw.len() > MAX_NUM_LEN || raw.bytes().any(|b| matches!(b, b'e' | b'E' | b'+')) {
        return Err(format!("invalid dB '{raw}'"));
    }
    let (neg, rest) = raw.strip_prefix('-').map_or((false, raw), |r| (true, r));
    let (int_p, frac_p) = match rest.split_once('.') {
        Some((i, f)) if !f.contains('.') && (1..=2).contains(&f.len()) => (i, f),
        Some(_) => return Err(format!("dB '{raw}': need 1-2 fractional digits")),
        None => (rest, ""),
    };
    if int_p.is_empty()
        || (int_p.len() > 1 && int_p.starts_with('0'))
        || !int_p.bytes().chain(frac_p.bytes()).all(|b| b.is_ascii_digit())
    {
        return Err(format!("bad dB '{raw}'"));
    }
    let whole: i64 = int_p.parse().map_err(|_| format!("overflow '{raw}'"))?;
    if whole > MAX_ABS_DB {
        return Err(format!("dB '{raw}' out of range"));
    }
    let frac = match frac_p.as_bytes() {
        [] => 0,
        [d] => i64::from(d - b'0') * 10,
        [a, b] => i64::from(a - b'0') * 10 + i64::from(b - b'0'),
        _ => unreachable!(),
    };
    let mag = whole.checked_mul(100).and_then(|v| v.checked_add(frac)).ok_or("cdB overflow")?;
    let signed = if neg { mag.checked_neg().ok_or("cdB overflow")? } else { mag };
    i32::try_from(signed).map_err(|_| format!("dB '{raw}' out of i32"))
}

/// Parse a strict finite decimal token (e.g. `"120"`, `"0.7071"`, `"-3.5"`) into `f64`.
/// Rejects scientific notation, `+`, leading zeros, > 6 fractional digits, and non-finite values.
pub fn parse_decimal_f64(raw: &str) -> Result<f64, String> {
    if raw.is_empty()
        || raw.len() > MAX_NUM_LEN
        || raw.bytes().any(|b| matches!(b, b'e' | b'E' | b'+'))
    {
        return Err(format!("invalid decimal '{raw}'"));
    }
    let rest = raw.strip_prefix('-').unwrap_or(raw);
    let (int_p, frac_p) = match rest.split_once('.') {
        Some((i, f)) if !f.contains('.') && (1..=MAX_DECIMAL_FRAC_DIGITS).contains(&f.len()) => {
            (i, f)
        }
        Some(_) => {
            return Err(format!(
                "decimal '{raw}': need 1-{MAX_DECIMAL_FRAC_DIGITS} fractional digits"
            ))
        }
        None => (rest, ""),
    };
    if int_p.is_empty()
        || (int_p.len() > 1 && int_p.starts_with('0'))
        || !int_p
            .bytes()
            .chain(frac_p.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(format!("bad decimal '{raw}'"));
    }
    let v: f64 = raw
        .parse()
        .map_err(|_| format!("unparseable decimal '{raw}'"))?;
    if !v.is_finite() {
        return Err(format!("non-finite decimal '{raw}'"));
    }
    Ok(if v == 0.0 { 0.0 } else { v })
}

impl JsonValue {
    pub fn as_object(&self) -> Result<&[(String, JsonValue)], String> {
        if let JsonValue::Object(e) = self { Ok(e) } else { Err("expected object".into()) }
    }
    pub fn as_array(&self) -> Result<&[JsonValue], String> {
        if let JsonValue::Array(a) = self { Ok(a) } else { Err("expected array".into()) }
    }
    pub fn as_str(&self) -> Result<&str, String> {
        if let JsonValue::String(s) = self { Ok(s) } else { Err("expected string".into()) }
    }
    pub fn as_number_str(&self) -> Result<&str, String> {
        if let JsonValue::Number(s) = self { Ok(s) } else { Err("expected number".into()) }
    }
    pub fn require_known_fields(&self, allowed: &[&str], ctx: &str) -> Result<(), String> {
        for (k, _) in self.as_object()? {
            if !allowed.contains(&k.as_str()) {
                return Err(format!("{ctx}: unknown field '{k}'"));
            }
        }
        Ok(())
    }
    pub fn get(&self, key: &str) -> Result<&JsonValue, String> {
        self.as_object()?.iter().find(|(k, _)| k == key).map(|(_, v)| v)
            .ok_or_else(|| format!("missing '{key}'"))
    }
    pub fn get_opt(&self, key: &str) -> Result<Option<&JsonValue>, String> {
        Ok(self.as_object()?.iter().find(|(k, _)| k == key).map(|(_, v)| v))
    }
    pub fn get_str(&self, key: &str) -> Result<&str, String> {
        self.get(key)?.as_str().map_err(|e| format!("'{key}': {e}"))
    }
    /// Parse a dB value represented as either an exact decimal JSON string (e.g. `"-23.00"`) or
    /// an exact JSON decimal number (e.g. `-23.00`) into integer `cdB` (0.01 dB), zero floats.
    pub fn get_cdb_str_or_num(&self, key: &str) -> Result<i32, String> {
        let raw = match self.get(key)? {
            JsonValue::String(s) | JsonValue::Number(s) => s.as_str(),
            _ => return Err(format!("'{key}': expected dB string or number")),
        };
        parse_cdb_decimal(raw).map_err(|e| format!("'{key}': {e}"))
    }
    /// Parse a strict finite decimal number or string into `f64`.
    pub fn get_decimal_f64(&self, key: &str) -> Result<f64, String> {
        let raw = match self.get(key)? {
            JsonValue::String(s) | JsonValue::Number(s) => s.as_str(),
            _ => return Err(format!("'{key}': expected decimal string or number")),
        };
        parse_decimal_f64(raw).map_err(|e| format!("'{key}': {e}"))
    }
    /// Parse an optional strict finite decimal number or string into `Option<f64>`.
    pub fn get_opt_decimal_f64(&self, key: &str) -> Result<Option<f64>, String> {
        match self.get_opt(key)? {
            None => Ok(None),
            Some(JsonValue::String(s) | JsonValue::Number(s)) => {
                parse_decimal_f64(s).map(Some).map_err(|e| format!("'{key}': {e}"))
            }
            Some(_) => Err(format!("'{key}': expected decimal string or number")),
        }
    }
    fn get_uint(&self, key: &str) -> Result<&str, String> {
        let raw = self.get(key)?.as_number_str().map_err(|e| format!("'{key}': {e}"))?;
        if !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("'{key}': expected uint, got '{raw}'"));
        }
        Ok(raw)
    }
    pub fn get_u32(&self, key: &str) -> Result<u32, String> {
        self.get_uint(key)?.parse().map_err(|_| format!("'{key}': u32 overflow"))
    }
    pub fn get_opt_u32(&self, key: &str) -> Result<Option<u32>, String> {
        match self.get_opt(key)? {
            None => Ok(None),
            Some(_) => self.get_u32(key).map(Some),
        }
    }
    pub fn get_array(&self, key: &str) -> Result<&[JsonValue], String> {
        self.get(key)?.as_array().map_err(|e| format!("'{key}': {e}"))
    }
}

pub fn parse(input: &str) -> Result<JsonValue, JsonError> {
    let mut p = Parser { b: input.as_bytes(), pos: 0, depth: 0 };
    let val = p.val()?;
    p.ws();
    if p.pos != p.b.len() { return Err(p.err("trailing data")); }
    Ok(val)
}

struct Parser<'a> { b: &'a [u8], pos: usize, depth: usize }

impl<'a> Parser<'a> {
    fn err(&self, m: impl Into<String>) -> JsonError { JsonError { offset: self.pos, message: m.into() } }
    fn peek(&self) -> Option<u8> { self.b.get(self.pos).copied() }
    fn next(&mut self) -> Option<u8> { let c = self.peek()?; self.pos += 1; Some(c) }
    fn ws(&mut self) { while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) { self.pos += 1; } }

    fn val(&mut self) -> Result<JsonValue, JsonError> {
        self.ws();
        match self.peek() {
            Some(b'{') => self.obj(),
            Some(b'[') => self.arr(),
            Some(b'"') => self.str().map(JsonValue::String),
            Some(b't') => self.lit(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.lit(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.lit(b"null", JsonValue::Null),
            Some(b'-' | b'0'..=b'9') => self.num(),
            Some(c) => Err(self.err(format!("unexpected '{}'", c as char))),
            None => Err(self.err("unexpected EOF")),
        }
    }

    fn lit(&mut self, l: &[u8], v: JsonValue) -> Result<JsonValue, JsonError> {
        if self.b[self.pos..].starts_with(l) { self.pos += l.len(); Ok(v) } else { Err(self.err("bad literal")) }
    }

    fn obj(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH { return Err(self.err("depth limit")); }
        self.depth += 1; self.pos += 1; self.ws();
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        if self.peek() == Some(b'}') { self.pos += 1; self.depth -= 1; return Ok(JsonValue::Object(entries)); }
        loop {
            self.ws();
            if self.peek() != Some(b'"') { return Err(self.err("expected key")); }
            let k = self.str()?;
            if entries.iter().any(|(ek, _)| ek == &k) { return Err(self.err(format!("duplicate key '{k}'"))); }
            self.ws();
            if self.next() != Some(b':') { return Err(self.err("expected ':'")); }
            entries.push((k, self.val()?));
            self.ws();
            match self.next() { Some(b',') => {} Some(b'}') => break, _ => return Err(self.err("expected ',' or '}'")) }
        }
        self.depth -= 1;
        Ok(JsonValue::Object(entries))
    }

    fn arr(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH { return Err(self.err("depth limit")); }
        self.depth += 1; self.pos += 1; self.ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') { self.pos += 1; self.depth -= 1; return Ok(JsonValue::Array(items)); }
        loop {
            items.push(self.val()?);
            self.ws();
            match self.next() { Some(b',') => {} Some(b']') => break, _ => return Err(self.err("expected ',' or ']'")) }
        }
        self.depth -= 1;
        Ok(JsonValue::Array(items))
    }

    fn str(&mut self) -> Result<String, JsonError> {
        if self.next() != Some(b'"') { return Err(self.err("expected '\"'")); }
        let mut out = String::new();
        while let Some(b) = self.next() {
            match b {
                b'"' => return Ok(out),
                b'\\' => match self.next().ok_or_else(|| self.err("eof escape"))? {
                    b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'), b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                    b'u' => {
                        let s = self.b.get(self.pos..self.pos + 4).ok_or_else(|| self.err("short \\u"))?;
                        let hex = std::str::from_utf8(s).ok().filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit()))
                            .ok_or_else(|| self.err("bad \\u"))?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| self.err("bad \\u"))?;
                        self.pos += 4;
                        out.push(char::from_u32(code).ok_or_else(|| self.err("bad scalar"))?);
                    }
                    _ => return Err(self.err("bad escape")),
                },
                0x00..=0x1F => return Err(self.err("control char")),
                b if b < 0x80 => out.push(b as char),
                b => {
                    let s = self.pos - 1;
                    let w = match b { 0xC0..=0xDF => 2, 0xE0..=0xEF => 3, 0xF0..=0xF7 => 4, _ => return Err(self.err("bad UTF-8")) };
                    let seq = self.b.get(s..s + w).ok_or_else(|| self.err("short UTF-8"))?;
                    out.push_str(std::str::from_utf8(seq).map_err(|_| self.err("bad UTF-8"))?);
                    self.pos = s + w;
                }
            }
        }
        Err(self.err("unterminated string"))
    }

    fn num(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') { self.pos += 1; }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; },
            _ => return Err(self.err("bad number")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) { return Err(self.err("bad frac")); }
            while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) { self.pos += 1; }
            if !matches!(self.peek(), Some(b'0'..=b'9')) { return Err(self.err("bad exp")); }
            while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
        }
        if self.pos - start > MAX_NUM_LEN { return Err(self.err("long number")); }
        Ok(JsonValue::Number(std::str::from_utf8(&self.b[start..self.pos]).map_err(|_| self.err("bad UTF-8"))?.to_string()))
    }
}
