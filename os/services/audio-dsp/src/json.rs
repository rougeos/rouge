// SPDX-License-Identifier: MIT
//! Minimal zero-dependency RFC 8259 JSON parser for speaker protection profiles.
//!
//! Security properties:
//! - Strict nesting depth limit (`MAX_DEPTH`).
//! - Rejects duplicate keys within any JSON object.
//! - Rejects non-finite floating-point values.
//! - Supports strict unknown-field denial on every object via `require_known_fields`.

use std::fmt;

const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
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
        write!(
            f,
            "JSON parse error at byte {}: {}",
            self.offset, self.message
        )
    }
}

impl std::error::Error for JsonError {}

impl JsonValue {
    pub fn as_object(&self) -> Result<&[(String, JsonValue)], String> {
        match self {
            JsonValue::Object(entries) => Ok(entries),
            _ => Err("expected JSON object".to_string()),
        }
    }

    pub fn as_array(&self) -> Result<&[JsonValue], String> {
        match self {
            JsonValue::Array(items) => Ok(items),
            _ => Err("expected JSON array".to_string()),
        }
    }

    pub fn as_str(&self) -> Result<&str, String> {
        match self {
            JsonValue::String(s) => Ok(s.as_str()),
            _ => Err("expected JSON string".to_string()),
        }
    }

    pub fn as_f64(&self) -> Result<f64, String> {
        match self {
            JsonValue::Number(n) if n.is_finite() => Ok(*n),
            _ => Err("expected finite JSON number".to_string()),
        }
    }

    pub fn require_known_fields(&self, allowed: &[&str], context: &str) -> Result<(), String> {
        let entries = self.as_object()?;
        for (key, _) in entries {
            if !allowed.contains(&key.as_str()) {
                return Err(format!("{context}: unknown field '{key}'"));
            }
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<&JsonValue, String> {
        let entries = self.as_object()?;
        entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or_else(|| format!("missing required field '{key}'"))
    }

    pub fn get_optional_str(&self, key: &str) -> Result<Option<String>, String> {
        let entries = self.as_object()?;
        match entries.iter().find(|(k, _)| k == key) {
            None => Ok(None),
            Some((_, JsonValue::Null)) => Ok(None),
            Some((_, JsonValue::String(s))) => Ok(Some(s.clone())),
            Some(_) => Err(format!("field '{key}': expected string or null")),
        }
    }

    pub fn get_str(&self, key: &str) -> Result<&str, String> {
        self.get(key)?
            .as_str()
            .map_err(|e| format!("field '{key}': {e}"))
    }

    pub fn get_f64(&self, key: &str) -> Result<f64, String> {
        self.get(key)?
            .as_f64()
            .map_err(|e| format!("field '{key}': {e}"))
    }

    pub fn get_usize(&self, key: &str) -> Result<usize, String> {
        let v = self.get_f64(key)?;
        // IEEE-754 f64 represents integers exactly up to 2^53 - 1.
        const MAX_EXACT_INT: f64 = 9_007_199_254_740_991.0;
        let cap = (usize::MAX as f64).min(MAX_EXACT_INT);
        if !v.is_finite() || v < 0.0 || v.fract() != 0.0 || v > cap {
            return Err(format!(
                "field '{key}': expected non-negative integer, got {v}"
            ));
        }
        Ok(v as usize)
    }

    pub fn get_u32(&self, key: &str) -> Result<u32, String> {
        let v = self.get_f64(key)?;
        if !v.is_finite() || v < 0.0 || v.fract() != 0.0 || v > u32::MAX as f64 {
            return Err(format!(
                "field '{key}': expected non-negative u32, got {v}"
            ));
        }
        Ok(v as u32)
    }

    pub fn get_u64(&self, key: &str) -> Result<u64, String> {
        let v = self.get_f64(key)?;
        // IEEE-754 f64 represents integers exactly up to 2^53 - 1.
        const MAX_EXACT_INT: f64 = 9_007_199_254_740_991.0;
        if !v.is_finite() || v < 0.0 || v.fract() != 0.0 || v > MAX_EXACT_INT {
            return Err(format!(
                "field '{key}': expected non-negative u64, got {v}"
            ));
        }
        Ok(v as u64)
    }

    pub fn get_array(&self, key: &str) -> Result<&[JsonValue], String> {
        self.get(key)?
            .as_array()
            .map_err(|e| format!("field '{key}': {e}"))
    }
}

pub fn parse(input: &str) -> Result<JsonValue, JsonError> {
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(parser.err("trailing characters after JSON value"));
    }
    Ok(val)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, msg: impl Into<String>) -> JsonError {
        JsonError {
            offset: self.pos,
            message: msg.into(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, JsonError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(self.err(format!("unexpected character '{}'", c as char))),
            None => Err(self.err("unexpected end of input")),
        }
    }

    fn parse_literal(&mut self, lit: &[u8], val: JsonValue) -> Result<JsonValue, JsonError> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(self.err("invalid literal"))
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("JSON nesting depth limit exceeded"));
        }
        self.depth += 1;
        self.pos += 1; // '{'
        self.skip_ws();
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected string key in object"));
            }
            let key = self.parse_string()?;
            if entries.iter().any(|(k, _)| k == &key) {
                return Err(self.err(format!("duplicate key '{key}' in object")));
            }
            self.skip_ws();
            if self.next() != Some(b':') {
                return Err(self.err("expected ':' after object key"));
            }
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b'}') => break,
                _ => return Err(self.err("expected ',' or '}' in object")),
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Object(entries))
    }

    fn parse_array(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("JSON nesting depth limit exceeded"));
        }
        self.depth += 1;
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let val = self.parse_value()?;
            items.push(val);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b']') => break,
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Array(items))
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        if self.next() != Some(b'"') {
            return Err(self.err("expected '\"'"));
        }
        let mut out = String::new();
        while let Some(b) = self.next() {
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.next().ok_or_else(|| self.err("unterminated escape"))?;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err(self.err("short unicode escape"));
                            }
                            let hex_bytes = &self.bytes[self.pos..self.pos + 4];
                            if !hex_bytes.iter().all(|b| b.is_ascii_hexdigit()) {
                                return Err(self.err("invalid hex in unicode escape"));
                            }
                            let hex = std::str::from_utf8(hex_bytes)
                                .map_err(|_| self.err("invalid utf8 in unicode escape"))?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| self.err("invalid hex in unicode escape"))?;
                            self.pos += 4;
                            let ch = char::from_u32(code)
                                .ok_or_else(|| self.err("invalid unicode scalar"))?;
                            out.push(ch);
                        }
                        _ => return Err(self.err("invalid escape sequence")),
                    }
                }
                0x00..=0x1F => return Err(self.err("unescaped control character in string")),
                _ => {
                    let start = self.pos - 1;
                    if b < 0x80 {
                        out.push(b as char);
                    } else {
                        let width = if b & 0xE0 == 0xC0 {
                            2
                        } else if b & 0xF0 == 0xE0 {
                            3
                        } else if b & 0xF8 == 0xF0 {
                            4
                        } else {
                            return Err(self.err("invalid UTF-8 lead byte"));
                        };
                        let end = start + width;
                        if end > self.bytes.len() {
                            return Err(self.err("truncated UTF-8 sequence"));
                        }
                        let s = std::str::from_utf8(&self.bytes[start..end])
                            .map_err(|_| self.err("invalid UTF-8 sequence"))?;
                        out.push_str(s);
                        self.pos = end;
                    }
                }
            }
        }
        Err(self.err("unterminated string"))
    }

    fn parse_number(&mut self) -> Result<JsonValue, JsonError> {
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
            _ => return Err(self.err("invalid number")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("expected digit after decimal point"));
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
                return Err(self.err("expected digit in exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.err("invalid utf8 in number"))?;
        let val: f64 = slice
            .parse()
            .map_err(|_| self.err("failed to parse float"))?;
        if !val.is_finite() {
            return Err(self.err("non-finite number"));
        }
        Ok(JsonValue::Number(val))
    }
}
