// SPDX-License-Identifier: MIT
//! Strict, bounded, zero-dependency TOML subset parser for declarative profiles.
//!
//! Supports tables (`[section]`), arrays of tables (`[[section.items]]`),
//! strings, booleans, arrays, and exact decimal/integer numbers (parsed without
//! floating-point arithmetic). Rejects duplicate keys, duplicate table headers,
//! unknown fields, NUL bytes, scientific notation, `NaN`, and `Inf`.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

pub const MAX_TOML_BYTES: usize = 64 * 1024;
const MAX_ARRAY_ITEMS: usize = 128;
const MAX_TOTAL_KEYS: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl ParseError {
    fn new(line: usize, msg: impl Into<String>) -> Self {
        Self { line, message: msg.into() }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TOML parse error at line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TomlValue {
    String(String),
    Bool(bool),
    /// Validated exact decimal or integer token (e.g. `"45"`, `"2.5"`, `"-10"`).
    /// No scientific notation, `NaN`, or `Inf`.
    Number(String),
    Array(Vec<TomlValue>),
    Table(TomlTable),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TomlTable {
    entries: BTreeMap<String, TomlValue>,
}

impl TomlTable {
    pub fn get(&self, key: &str) -> Option<&TomlValue> {
        self.entries.get(key)
    }

    pub fn require_known_fields(&self, allowed: &[&str], ctx: &str) -> Result<(), String> {
        for key in self.entries.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(format!("unknown field '{key}' in {ctx}"));
            }
        }
        Ok(())
    }

    pub fn get_str(&self, key: &str) -> Result<&str, String> {
        match self.entries.get(key) {
            Some(TomlValue::String(s)) => Ok(s.as_str()),
            Some(_) => Err(format!("field '{key}' must be a string")),
            None => Err(format!("missing required string field '{key}'")),
        }
    }

    pub fn get_optional_str(&self, key: &str) -> Result<Option<String>, String> {
        match self.entries.get(key) {
            Some(TomlValue::String(s)) => Ok(Some(s.clone())),
            Some(_) => Err(format!("field '{key}' must be a string")),
            None => Ok(None),
        }
    }

    pub fn get_bool(&self, key: &str) -> Result<bool, String> {
        match self.entries.get(key) {
            Some(TomlValue::Bool(b)) => Ok(*b),
            Some(_) => Err(format!("field '{key}' must be a boolean")),
            None => Err(format!("missing required boolean field '{key}'")),
        }
    }

    pub fn get_u16(&self, key: &str) -> Result<u16, String> {
        let raw = self.get_number_token(key)?;
        if raw.contains('.') || raw.starts_with('-') {
            return Err(format!("field '{key}' must be a non-negative integer"));
        }
        raw.parse::<u16>().map_err(|_| format!("field '{key}' out of u16 range"))
    }

    pub fn get_u32(&self, key: &str) -> Result<u32, String> {
        let raw = self.get_number_token(key)?;
        if raw.contains('.') || raw.starts_with('-') {
            return Err(format!("field '{key}' must be a non-negative integer"));
        }
        raw.parse::<u32>().map_err(|_| format!("field '{key}' out of u32 range"))
    }

    pub fn get_u64(&self, key: &str) -> Result<u64, String> {
        let raw = self.get_number_token(key)?;
        if raw.contains('.') || raw.starts_with('-') {
            return Err(format!("field '{key}' must be a non-negative integer"));
        }
        raw.parse::<u64>().map_err(|_| format!("field '{key}' out of u64 range"))
    }

    /// Parse a non-negative fixed-point decimal number with at most `frac_digits`
    /// fractional digits into an exact scaled `u64` (e.g. `frac_digits = 3` parses
    /// `"2.5"` as `2500`). Zero floating-point arithmetic.
    pub fn get_fixed_u64(&self, key: &str, frac_digits: u32) -> Result<u64, String> {
        let raw = self.get_number_token(key)?;
        parse_fixed_u64(raw, frac_digits).map_err(|e| format!("field '{key}': {e}"))
    }

    /// Parse a non-negative fixed-point decimal number into `u16` bounded by `max_val`.
    pub fn get_fixed_u16(&self, key: &str, frac_digits: u32, max_val: u16) -> Result<u16, String> {
        let scaled = self.get_fixed_u64(key, frac_digits)?;
        if scaled > u64::from(max_val) {
            return Err(format!("field '{key}' exceeds maximum scaled value {max_val}"));
        }
        Ok(scaled as u16)
    }

    pub fn get_string_array(&self, key: &str) -> Result<Vec<String>, String> {
        match self.entries.get(key) {
            Some(TomlValue::Array(items)) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    match item {
                        TomlValue::String(s) => out.push(s.clone()),
                        _ => return Err(format!("field '{key}' must be an array of strings")),
                    }
                }
                Ok(out)
            }
            Some(_) => Err(format!("field '{key}' must be an array")),
            None => Err(format!("missing required array field '{key}'")),
        }
    }

    pub fn get_table(&self, key: &str) -> Result<&TomlTable, String> {
        match self.entries.get(key) {
            Some(TomlValue::Table(t)) => Ok(t),
            Some(_) => Err(format!("field '{key}' must be a table")),
            None => Err(format!("missing required table '[{key}]'")),
        }
    }

    pub fn get_optional_table(&self, key: &str) -> Result<Option<&TomlTable>, String> {
        match self.entries.get(key) {
            Some(TomlValue::Table(t)) => Ok(Some(t)),
            Some(_) => Err(format!("field '{key}' must be a table")),
            None => Ok(None),
        }
    }

    pub fn get_table_array(&self, key: &str) -> Result<Vec<&TomlTable>, String> {
        match self.entries.get(key) {
            Some(TomlValue::Array(items)) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    match item {
                        TomlValue::Table(t) => out.push(t),
                        _ => return Err(format!("field '{key}' must be an array of tables")),
                    }
                }
                Ok(out)
            }
            Some(_) => Err(format!("field '{key}' must be an array of tables")),
            None => Err(format!("missing required array of tables '{key}'")),
        }
    }

    fn get_number_token(&self, key: &str) -> Result<&str, String> {
        match self.entries.get(key) {
            Some(TomlValue::Number(n)) => Ok(n.as_str()),
            Some(_) => Err(format!("field '{key}' must be a number")),
            None => Err(format!("missing required numeric field '{key}'")),
        }
    }
}

/// Strictly parse a non-negative decimal string into an exact integer scaled by
/// `10^frac_digits`. Rejects negative signs, scientific notation, NaN/Inf,
/// leading zeros (`01`), or more than `frac_digits` fractional digits.
pub fn parse_fixed_u64(raw: &str, frac_digits: u32) -> Result<u64, String> {
    if raw.is_empty() || raw.starts_with('-') || raw.starts_with('+') {
        return Err(format!("expected non-negative decimal number, got '{raw}'"));
    }
    let scale = 10u64
        .checked_pow(frac_digits)
        .ok_or_else(|| "fixed-point scale overflow".to_string())?;
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => {
            if f.contains('.') {
                return Err(format!("invalid decimal '{raw}'"));
            }
            (i, Some(f))
        }
        None => (raw, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("invalid integer part in '{raw}'"));
    }
    if int_part.len() > 1 && int_part.starts_with('0') {
        return Err(format!("leading zero not allowed in '{raw}'"));
    }
    let whole = int_part
        .parse::<u64>()
        .map_err(|_| format!("number '{raw}' overflows u64"))?;
    let mut total = whole
        .checked_mul(scale)
        .ok_or_else(|| format!("number '{raw}' overflows scaled u64"))?;

    if let Some(frac) = frac_part {
        if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid fractional part in '{raw}'"));
        }
        if frac.len() > frac_digits as usize {
            return Err(format!(
                "'{raw}' has more than {frac_digits} fractional digits"
            ));
        }
        let mut frac_val = 0u64;
        for b in frac.bytes() {
            frac_val = frac_val
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(b - b'0')))
                .ok_or_else(|| format!("fractional overflow in '{raw}'"))?;
        }
        let pad = frac_digits - frac.len() as u32;
        let frac_scaled = frac_val
            .checked_mul(10u64.pow(pad))
            .ok_or_else(|| format!("fractional scale overflow in '{raw}'"))?;
        total = total
            .checked_add(frac_scaled)
            .ok_or_else(|| format!("number '{raw}' overflows scaled u64"))?;
    }
    Ok(total)
}

#[derive(Debug, Clone)]
enum TargetTable {
    Root,
    Table(Vec<String>),
    ArrayTable { path: Vec<String>, index: usize },
}

pub fn parse(src: &str) -> Result<TomlTable, ParseError> {
    if src.len() > MAX_TOML_BYTES {
        return Err(ParseError::new(
            1,
            format!("input exceeds {MAX_TOML_BYTES} bytes"),
        ));
    }
    if src.as_bytes().contains(&0) {
        return Err(ParseError::new(1, "NUL byte not allowed in TOML"));
    }

    let mut parser = Parser {
        bytes: src.as_bytes(),
        pos: 0,
        line: 1,
        root: TomlTable::default(),
        target: TargetTable::Root,
        explicit_tables: HashSet::new(),
        total_keys: 0,
    };
    parser.parse_document()?;
    Ok(parser.root)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    root: TomlTable,
    target: TargetTable,
    explicit_tables: HashSet<Vec<String>>,
    total_keys: usize,
}

impl Parser<'_> {
    fn parse_document(&mut self) -> Result<(), ParseError> {
        loop {
            self.skip_ws_and_comments_and_newlines();
            if self.pos >= self.bytes.len() {
                break;
            }
            match self.bytes[self.pos] {
                b'[' => self.parse_header()?,
                _ => self.parse_key_value()?,
            }
        }
        Ok(())
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
        }
        Some(b)
    }

    fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some(b'#') {
            while let Some(b) = self.peek() {
                if b == b'\n' {
                    break;
                }
                self.pos += 1;
            }
        }
    }

    fn skip_ws_and_comments_and_newlines(&mut self) {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
                let _ = self.bump();
            }
            if self.peek() == Some(b'#') {
                self.skip_comment();
            } else {
                break;
            }
        }
    }

    fn expect_eol_or_eof(&mut self) -> Result<(), ParseError> {
        self.skip_inline_ws();
        self.skip_comment();
        match self.peek() {
            None => Ok(()),
            Some(b'\n') => {
                let _ = self.bump();
                Ok(())
            }
            Some(b'\r') => {
                self.pos += 1;
                if self.peek() == Some(b'\n') {
                    let _ = self.bump();
                    Ok(())
                } else {
                    Err(ParseError::new(self.line, "bare CR not allowed"))
                }
            }
            Some(other) => Err(ParseError::new(
                self.line,
                format!("unexpected trailing character '{}'", other as char),
            )),
        }
    }

    fn parse_bare_key(&mut self) -> Result<String, ParseError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(ParseError::new(self.line, "expected key name"));
        }
        Ok(std::str::from_utf8(&self.bytes[start..self.pos])
            .expect("ASCII key")
            .to_string())
    }

    fn parse_dotted_path(&mut self) -> Result<Vec<String>, ParseError> {
        let mut path = Vec::new();
        loop {
            self.skip_inline_ws();
            path.push(self.parse_bare_key()?);
            self.skip_inline_ws();
            if self.peek() == Some(b'.') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if path.len() > 4 {
            return Err(ParseError::new(self.line, "table path nested too deeply"));
        }
        Ok(path)
    }

    fn parse_header(&mut self) -> Result<(), ParseError> {
        let line = self.line;
        self.pos += 1;
        let is_array = if self.peek() == Some(b'[') {
            self.pos += 1;
            true
        } else {
            false
        };
        let path = self.parse_dotted_path()?;
        if self.peek() != Some(b']') {
            return Err(ParseError::new(line, "expected ']' to close header"));
        }
        self.pos += 1;
        if is_array {
            if self.peek() != Some(b']') {
                return Err(ParseError::new(
                    line,
                    "expected ']]' to close array-of-tables header",
                ));
            }
            self.pos += 1;
        }
        self.expect_eol_or_eof()?;

        if is_array {
            let (parent_path, leaf) = path.split_at(path.len() - 1);
            let parent = self.ensure_table_path(parent_path, line)?;
            let entry = parent
                .entries
                .entry(leaf[0].clone())
                .or_insert_with(|| TomlValue::Array(Vec::new()));
            let arr = match entry {
                TomlValue::Array(arr) => arr,
                _ => {
                    return Err(ParseError::new(
                        line,
                        format!("'{}' is not an array of tables", path.join(".")),
                    ));
                }
            };
            if arr.len() >= MAX_ARRAY_ITEMS {
                return Err(ParseError::new(
                    line,
                    format!("array '{}' exceeds {MAX_ARRAY_ITEMS} entries", path.join(".")),
                ));
            }
            if arr.iter().any(|v| !matches!(v, TomlValue::Table(_))) {
                return Err(ParseError::new(
                    line,
                    format!("'{}' already contains non-table items", path.join(".")),
                ));
            }
            let idx = arr.len();
            arr.push(TomlValue::Table(TomlTable::default()));
            self.target = TargetTable::ArrayTable { path, index: idx };
        } else {
            if !self.explicit_tables.insert(path.clone()) {
                return Err(ParseError::new(
                    line,
                    format!("duplicate table header '[{}]'", path.join(".")),
                ));
            }
            let _ = self.ensure_table_path(&path, line)?;
            self.target = TargetTable::Table(path);
        }
        Ok(())
    }

    fn ensure_table_path<'b>(
        &'b mut self,
        path: &[String],
        line: usize,
    ) -> Result<&'b mut TomlTable, ParseError> {
        let mut cur = &mut self.root;
        for seg in path {
            let entry = cur
                .entries
                .entry(seg.clone())
                .or_insert_with(|| TomlValue::Table(TomlTable::default()));
            cur = match entry {
                TomlValue::Table(t) => t,
                _ => {
                    return Err(ParseError::new(
                        line,
                        format!("'{seg}' conflicts with existing non-table value"),
                    ));
                }
            };
        }
        Ok(cur)
    }

    fn current_table_mut(&mut self, line: usize) -> Result<&mut TomlTable, ParseError> {
        let target = self.target.clone();
        match target {
            TargetTable::Root => Ok(&mut self.root),
            TargetTable::Table(path) => self.ensure_table_path(&path, line),
            TargetTable::ArrayTable { path, index } => {
                let (parent_path, leaf) = path.split_at(path.len() - 1);
                let parent = self.ensure_table_path(parent_path, line)?;
                match parent.entries.get_mut(&leaf[0]) {
                    Some(TomlValue::Array(arr)) => match arr.get_mut(index) {
                        Some(TomlValue::Table(t)) => Ok(t),
                        _ => Err(ParseError::new(line, "internal array table index error")),
                    },
                    _ => Err(ParseError::new(line, "internal array table lookup error")),
                }
            }
        }
    }

    fn parse_key_value(&mut self) -> Result<(), ParseError> {
        let line = self.line;
        self.total_keys += 1;
        if self.total_keys > MAX_TOTAL_KEYS {
            return Err(ParseError::new(
                line,
                format!("profile exceeds {MAX_TOTAL_KEYS} key-value entries"),
            ));
        }
        let key = self.parse_bare_key()?;
        self.skip_inline_ws();
        if self.peek() != Some(b'=') {
            return Err(ParseError::new(line, format!("expected '=' after '{key}'")));
        }
        self.pos += 1;
        self.skip_inline_ws();
        let val = self.parse_value()?;
        self.expect_eol_or_eof()?;

        let tbl = self.current_table_mut(line)?;
        if tbl.entries.contains_key(&key) {
            return Err(ParseError::new(line, format!("duplicate key '{key}'")));
        }
        tbl.entries.insert(key, val);
        Ok(())
    }

    fn parse_value(&mut self) -> Result<TomlValue, ParseError> {
        let line = self.line;
        match self.peek() {
            Some(b'"') => self.parse_string().map(TomlValue::String),
            Some(b'[') => self.parse_array().map(TomlValue::Array),
            Some(b't') => self.parse_keyword(b"true", TomlValue::Bool(true)),
            Some(b'f') => self.parse_keyword(b"false", TomlValue::Bool(false)),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(TomlValue::Number),
            Some(other) => Err(ParseError::new(
                line,
                format!("unexpected value starting with '{}'", other as char),
            )),
            None => Err(ParseError::new(line, "unexpected EOF while parsing value")),
        }
    }

    fn parse_keyword(&mut self, kw: &[u8], val: TomlValue) -> Result<TomlValue, ParseError> {
        let line = self.line;
        if self.bytes[self.pos..].starts_with(kw) {
            let next_pos = self.pos + kw.len();
            if let Some(&b) = self.bytes.get(next_pos)
                && (b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            {
                return Err(ParseError::new(line, "invalid bare identifier"));
            }
            self.pos = next_pos;
            Ok(val)
        } else {
            Err(ParseError::new(line, "invalid literal value"))
        }
    }

    fn parse_string(&mut self) -> Result<String, ParseError> {
        let line = self.line;
        self.pos += 1;
        let mut out = String::new();
        while let Some(b) = self.peek() {
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    match self.peek() {
                        Some(b'"') => {
                            self.pos += 1;
                            out.push('"');
                        }
                        Some(b'\\') => {
                            self.pos += 1;
                            out.push('\\');
                        }
                        Some(b'n') => {
                            self.pos += 1;
                            out.push('\n');
                        }
                        Some(b'r') => {
                            self.pos += 1;
                            out.push('\r');
                        }
                        Some(b't') => {
                            self.pos += 1;
                            out.push('\t');
                        }
                        _ => return Err(ParseError::new(line, "unsupported string escape")),
                    }
                }
                b'\n' | b'\r' => {
                    return Err(ParseError::new(line, "unterminated string literal"));
                }
                0x00..=0x08 | 0x0b..=0x1f | 0x7f => {
                    return Err(ParseError::new(line, "control character in string literal"));
                }
                _ => {
                    let rest = &self.bytes[self.pos..];
                    let s = std::str::from_utf8(rest)
                        .map_err(|_| ParseError::new(line, "invalid UTF-8 in string"))?;
                    let ch = s.chars().next().expect("non-empty UTF-8");
                    self.pos += ch.len_utf8();
                    out.push(ch);
                }
            }
        }
        Err(ParseError::new(line, "unterminated string literal"))
    }

    fn parse_number(&mut self) -> Result<String, ParseError> {
        let line = self.line;
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let int_start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.pos == int_start {
            return Err(ParseError::new(line, "invalid number"));
        }
        if self.pos - int_start > 1 && self.bytes[int_start] == b'0' {
            return Err(ParseError::new(line, "leading zero in number"));
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let frac_start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err(ParseError::new(line, "trailing decimal point in number"));
            }
        }
        if let Some(b) = self.peek()
            && (b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'+' | b'-'))
        {
            return Err(ParseError::new(
                line,
                "invalid numeric suffix (scientific notation and underscores rejected)",
            ));
        }
        Ok(std::str::from_utf8(&self.bytes[start..self.pos])
            .expect("ASCII number")
            .to_string())
    }

    fn parse_array(&mut self) -> Result<Vec<TomlValue>, ParseError> {
        let line = self.line;
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_comments_and_newlines();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(items);
            }
            if items.len() >= MAX_ARRAY_ITEMS {
                return Err(ParseError::new(
                    line,
                    format!("array exceeds {MAX_ARRAY_ITEMS} items"),
                ));
            }
            items.push(self.parse_value()?);
            self.skip_ws_and_comments_and_newlines();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(items);
                }
                _ => {
                    return Err(ParseError::new(self.line, "expected ',' or ']' in array"));
                }
            }
        }
    }
}
