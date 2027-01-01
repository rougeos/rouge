// SPDX-License-Identifier: GPL-3.0-only
//! Minimal strict RFC 8259 JSON parser and encoder (zero external crates,
//! depth limit, duplicate-key rejection, strict integer and string accessors).

use std::collections::HashSet;
use std::fmt;

const MAX_DEPTH: usize = 32;
const MAX_NUM_LEN: usize = 64;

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

impl JsonValue {
    pub fn as_object(&self) -> Result<&[(String, JsonValue)], String> {
        match self {
            JsonValue::Object(entries) => Ok(entries),
            _ => Err("expected JSON object".into()),
        }
    }

    pub fn as_array(&self) -> Result<&[JsonValue], String> {
        match self {
            JsonValue::Array(items) => Ok(items),
            _ => Err("expected JSON array".into()),
        }
    }

    pub fn as_str(&self) -> Result<&str, String> {
        match self {
            JsonValue::String(s) => Ok(s),
            _ => Err("expected JSON string".into()),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            JsonValue::Bool(b) => Ok(*b),
            _ => Err("expected JSON boolean".into()),
        }
    }

    pub fn as_number_str(&self) -> Result<&str, String> {
        match self {
            JsonValue::Number(n) => Ok(n),
            _ => Err("expected JSON number".into()),
        }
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
        self.as_object()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or_else(|| format!("missing field '{key}'"))
    }

    pub fn get_opt(&self, key: &str) -> Result<Option<&JsonValue>, String> {
        Ok(self.as_object()?.iter().find(|(k, _)| k == key).map(|(_, v)| v))
    }

    pub fn get_str(&self, key: &str) -> Result<&str, String> {
        self.get(key)?.as_str().map_err(|e| format!("'{key}': {e}"))
    }

    pub fn get_bool(&self, key: &str) -> Result<bool, String> {
        self.get(key)?.as_bool().map_err(|e| format!("'{key}': {e}"))
    }

    pub fn get_u64(&self, key: &str) -> Result<u64, String> {
        let raw = self
            .get(key)?
            .as_number_str()
            .map_err(|e| format!("'{key}': {e}"))?;
        if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("'{key}': expected unsigned integer"));
        }
        raw.parse::<u64>()
            .map_err(|_| format!("'{key}': u64 overflow"))
    }

    pub fn get_u32(&self, key: &str) -> Result<u32, String> {
        let v = self.get_u64(key)?;
        u32::try_from(v).map_err(|_| format!("'{key}': u32 overflow"))
    }

    pub fn get_array(&self, key: &str) -> Result<&[JsonValue], String> {
        self.get(key)?
            .as_array()
            .map_err(|e| format!("'{key}': {e}"))
    }
}

/// Encode a UTF-8 string as a JSON string literal (including quotes).
pub fn encode_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Encode a slice of strings as a JSON string array.
pub fn encode_string_array(items: &[String]) -> String {
    let mut out = String::from("[");
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&encode_string(item));
    }
    out.push(']');
    out
}

pub fn parse(input: &str) -> Result<JsonValue, JsonError> {
    let mut p = Parser {
        b: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    let val = p.val()?;
    p.ws();
    if p.pos != p.b.len() {
        return Err(p.err("trailing data"));
    }
    Ok(val)
}

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, m: impl Into<String>) -> JsonError {
        JsonError {
            offset: self.pos,
            message: m.into(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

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

    fn lit(&mut self, literal: &[u8], value: JsonValue) -> Result<JsonValue, JsonError> {
        if self.b[self.pos..].starts_with(literal) {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err(self.err("bad literal"))
        }
    }

    fn obj(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("depth limit"));
        }
        self.depth += 1;
        self.pos += 1;
        self.ws();
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected key"));
            }
            let k = self.str()?;
            if !seen.insert(k.clone()) {
                return Err(self.err(format!("duplicate key '{k}'")));
            }
            self.ws();
            if self.next() != Some(b':') {
                return Err(self.err("expected ':'"));
            }
            entries.push((k, self.val()?));
            self.ws();
            match self.next() {
                Some(b',') => {}
                Some(b'}') => break,
                _ => return Err(self.err("expected ',' or '}'")),
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Object(entries))
    }

    fn arr(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("depth limit"));
        }
        self.depth += 1;
        self.pos += 1;
        self.ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.val()?);
            self.ws();
            match self.next() {
                Some(b',') => {}
                Some(b']') => break,
                _ => return Err(self.err("expected ',' or ']'")),
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Array(items))
    }

    fn parse_u16_hex(&mut self) -> Result<u16, JsonError> {
        let s = self
            .b
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| self.err("short \\u escape"))?;
        let hex = std::str::from_utf8(s)
            .ok()
            .filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or_else(|| self.err("bad \\u escape"))?;
        let code = u16::from_str_radix(hex, 16).map_err(|_| self.err("bad \\u escape"))?;
        self.pos += 4;
        Ok(code)
    }

    fn str(&mut self) -> Result<String, JsonError> {
        if self.next() != Some(b'"') {
            return Err(self.err("expected '\"'"));
        }
        let mut out = String::new();
        while let Some(b) = self.next() {
            match b {
                b'"' => return Ok(out),
                b'\\' => match self.next().ok_or_else(|| self.err("eof escape"))? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_u16_hex()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.b.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return Err(self.err("unpaired high surrogate"));
                            }
                            self.pos += 2;
                            let low = self.parse_u16_hex()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(self.err("invalid low surrogate"));
                            }
                            let cp = 0x10000
                                + (((u32::from(code) - 0xD800) << 10)
                                    | (u32::from(low) - 0xDC00));
                            let ch = char::from_u32(cp).ok_or_else(|| self.err("bad scalar"))?;
                            out.push(ch);
                        } else {
                            let ch = char::from_u32(u32::from(code))
                                .ok_or_else(|| self.err("bad scalar"))?;
                            out.push(ch);
                        }
                    }
                    _ => return Err(self.err("bad escape")),
                },
                0x00..=0x1F => return Err(self.err("control char")),
                b if b < 0x80 => out.push(b as char),
                b => {
                    let s = self.pos - 1;
                    let w = match b {
                        0xC0..=0xDF => 2,
                        0xE0..=0xEF => 3,
                        0xF0..=0xF7 => 4,
                        _ => return Err(self.err("bad UTF-8")),
                    };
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
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.err("bad number")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("bad fraction"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("bad exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if self.pos - start > MAX_NUM_LEN {
            return Err(self.err("long number"));
        }
        let s = std::str::from_utf8(&self.b[start..self.pos])
            .map_err(|_| self.err("bad UTF-8"))?
            .to_string();
        Ok(JsonValue::Number(s))
    }
}
