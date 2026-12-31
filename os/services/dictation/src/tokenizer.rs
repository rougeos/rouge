// SPDX-License-Identifier: GPL-3.0-only
//! Zero-dependency BPE tokenizer decoder loaded exclusively from a verified
//! `tokenizer.json` byte slice (SentencePiece-style `▁` metaspace and `<0xNN>`
//! byte fallback).

use std::collections::{HashMap, HashSet};

pub const EOS_TOKEN_ID: u32 = 3;
const MAX_VOCAB_ID: usize = 512_000;

#[derive(Debug, Clone)]
pub struct Tokenizer {
    pub id_to_token: Vec<String>,
    pub token_to_id: HashMap<String, u32>,
    pub special_ids: HashSet<u32>,
}

impl Tokenizer {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let _ = std::str::from_utf8(bytes).map_err(|_| "tokenizer.json is not valid UTF-8")?;

        let mut special_ids = HashSet::new();
        let mut token_to_id: HashMap<String, u32> = HashMap::new();
        let mut max_id = 0usize;

        if let Some(added_pos) = find_json_key(bytes, 0, "added_tokens") {
            let mut p = skip_ws(bytes, added_pos);
            if p < bytes.len() && bytes[p] == b'[' {
                p += 1;
                loop {
                    p = skip_ws(bytes, p);
                    if p >= bytes.len() || bytes[p] == b']' {
                        break;
                    }
                    if bytes[p] == b',' {
                        p += 1;
                        continue;
                    }
                    if bytes[p] != b'{' {
                        return Err("unexpected token in added_tokens".into());
                    }
                    let obj_end = skip_json_value(bytes, p)?;
                    let obj = &bytes[p..obj_end];
                    let id = parse_obj_u32(obj, "id");
                    let content = parse_obj_string(obj, "content");
                    let is_special = parse_obj_bool(obj, "special").unwrap_or(false);
                    if let (Some(id), Some(c)) = (id, content) {
                        if (id as usize) > MAX_VOCAB_ID {
                            return Err("tokenizer id exceeds limit".into());
                        }
                        if is_special {
                            special_ids.insert(id);
                        }
                        max_id = max_id.max(id as usize);
                        token_to_id.insert(c, id);
                    }
                    p = obj_end;
                }
            }
        }

        let model_pos = find_json_key(bytes, 0, "model")
            .ok_or_else(|| "tokenizer.json missing 'model'".to_string())?;
        let vocab_pos = find_json_key(bytes, model_pos, "vocab")
            .ok_or_else(|| "tokenizer.json missing 'model.vocab'".to_string())?;
        let mut p = skip_ws(bytes, vocab_pos);
        if p >= bytes.len() || bytes[p] != b'{' {
            return Err("tokenizer.json model.vocab is not a JSON object".into());
        }
        p += 1;

        while p < bytes.len() {
            p = skip_ws(bytes, p);
            if p >= bytes.len() || bytes[p] == b'}' {
                break;
            }
            if bytes[p] == b',' {
                p += 1;
                continue;
            }
            let (tok, next_p) = parse_json_string(bytes, p)?;
            p = skip_ws(bytes, next_p);
            if p >= bytes.len() || bytes[p] != b':' {
                return Err("expected ':' in model.vocab".into());
            }
            p = skip_ws(bytes, p + 1);
            let (id, next_p) = parse_json_u32(bytes, p)?;
            if (id as usize) > MAX_VOCAB_ID {
                return Err("tokenizer vocab id exceeds limit".into());
            }
            p = next_p;
            max_id = max_id.max(id as usize);
            token_to_id.insert(tok, id);
        }

        let mut id_to_token = vec![String::new(); max_id + 1];
        for (tok, &id) in &token_to_id {
            id_to_token[id as usize] = tok.clone();
        }
        for id in 0..=3u32 {
            special_ids.insert(id);
        }

        Ok(Self {
            id_to_token,
            token_to_id,
            special_ids,
        })
    }

    pub fn token_id(&self, token: &str) -> Result<u32, String> {
        self.token_to_id
            .get(token)
            .copied()
            .ok_or_else(|| format!("token '{token}' not found in tokenizer.json"))
    }

    pub fn build_prompt(&self, lang: &str, mode: &str, pnc: bool) -> Result<Vec<u32>, String> {
        let pnc_tok = if pnc { "<|pnc|>" } else { "<|nopnc|>" };
        let mode_tok = match mode {
            "verbatim" => "<|verbatim|>",
            "clean" => "<|clean|>",
            _ => return Err("unsupported transcript mode".into()),
        };
        let lang_tok = if lang == "auto" || lang == "unklang" {
            "<|unklang|>".to_string()
        } else {
            format!("<|{lang}|>")
        };
        Ok(vec![
            self.token_id("\u{2581}")?,
            self.token_id("<|startofcontext|>")?,
            self.token_id("<|startoftranscript|>")?,
            self.token_id(pnc_tok)?,
            self.token_id(mode_tok)?,
            self.token_id(&lang_tok)?,
        ])
    }

    pub fn decode(&self, ids: &[u32], skip_special_tokens: bool) -> String {
        let mut raw_bytes: Vec<u8> = Vec::new();
        for &id in ids {
            if skip_special_tokens && self.special_ids.contains(&id) {
                continue;
            }
            let Some(tok) = self.id_to_token.get(id as usize) else {
                continue;
            };
            if tok.len() == 6 && tok.starts_with("<0x") && tok.ends_with('>') {
                if let Ok(b) = u8::from_str_radix(&tok[3..5], 16) {
                    raw_bytes.push(b);
                    continue;
                }
            }
            let replaced = tok.replace('\u{2581}', " ");
            raw_bytes.extend_from_slice(replaced.as_bytes());
        }
        let s = String::from_utf8_lossy(&raw_bytes);
        s.strip_prefix(' ').unwrap_or(&s).to_string()
    }
}

fn skip_ws(b: &[u8], mut p: usize) -> usize {
    while p < b.len() && matches!(b[p], b' ' | b'\n' | b'\r' | b'\t') {
        p += 1;
    }
    p
}

fn parse_json_u32(b: &[u8], mut p: usize) -> Result<(u32, usize), String> {
    let start = p;
    while p < b.len() && b[p].is_ascii_digit() {
        p += 1;
    }
    if p == start {
        return Err("expected unsigned integer in JSON".into());
    }
    let v = std::str::from_utf8(&b[start..p])
        .map_err(|e| e.to_string())?
        .parse::<u32>()
        .map_err(|e| e.to_string())?;
    Ok((v, p))
}

fn parse_json_string(b: &[u8], mut p: usize) -> Result<(String, usize), String> {
    if p >= b.len() || b[p] != b'"' {
        return Err("expected '\"' in JSON string".into());
    }
    p += 1;
    let mut out = String::new();
    while p < b.len() {
        let c = b[p];
        if c == b'"' {
            return Ok((out, p + 1));
        }
        if c == b'\\' {
            p += 1;
            if p >= b.len() {
                return Err("EOF in JSON escape".into());
            }
            match b[p] {
                b'"' => {
                    out.push('"');
                    p += 1;
                }
                b'\\' => {
                    out.push('\\');
                    p += 1;
                }
                b'/' => {
                    out.push('/');
                    p += 1;
                }
                b'b' => {
                    out.push('\x08');
                    p += 1;
                }
                b'f' => {
                    out.push('\x0c');
                    p += 1;
                }
                b'n' => {
                    out.push('\n');
                    p += 1;
                }
                b'r' => {
                    out.push('\r');
                    p += 1;
                }
                b't' => {
                    out.push('\t');
                    p += 1;
                }
                b'u' => {
                    if p + 5 > b.len() {
                        return Err("EOF in \\uXXXX escape".into());
                    }
                    let hex = std::str::from_utf8(&b[p + 1..p + 5]).map_err(|e| e.to_string())?;
                    let code = u16::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                    p += 5;
                    if (0xD800..=0xDBFF).contains(&code)
                        && p + 6 <= b.len()
                        && b[p] == b'\\'
                        && b[p + 1] == b'u'
                    {
                        let hex2 =
                            std::str::from_utf8(&b[p + 2..p + 6]).map_err(|e| e.to_string())?;
                        let low = u16::from_str_radix(hex2, 16).map_err(|e| e.to_string())?;
                        let cp = 0x10000
                            + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                        if let Some(ch) = char::from_u32(cp) {
                            out.push(ch);
                        }
                        p += 6;
                    } else if let Some(ch) = char::from_u32(u32::from(code)) {
                        out.push(ch);
                    }
                }
                other => {
                    out.push(other as char);
                    p += 1;
                }
            }
        } else if c < 0x80 {
            out.push(c as char);
            p += 1;
        } else {
            let end = (p + 4).min(b.len());
            let s = match std::str::from_utf8(&b[p..end]) {
                Ok(s) => s,
                Err(e) => std::str::from_utf8(&b[p..p + e.valid_up_to()])
                    .map_err(|e| e.to_string())?,
            };
            let ch = s.chars().next().ok_or_else(|| "bad UTF-8".to_string())?;
            out.push(ch);
            p += ch.len_utf8();
        }
    }
    Err("unterminated JSON string".into())
}

fn skip_json_value(b: &[u8], p: usize) -> Result<usize, String> {
    let p = skip_ws(b, p);
    if p >= b.len() {
        return Err("EOF skipping JSON value".into());
    }
    match b[p] {
        b'"' => Ok(parse_json_string(b, p)?.1),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut i = p;
            while i < b.len() {
                match b[i] {
                    b'"' => i = parse_json_string(b, i)?.1,
                    b'{' | b'[' => {
                        depth += 1;
                        i += 1;
                    }
                    b'}' | b']' => {
                        depth -= 1;
                        i += 1;
                        if depth == 0 {
                            return Ok(i);
                        }
                    }
                    _ => i += 1,
                }
            }
            Err("unterminated JSON container".into())
        }
        _ => {
            let mut i = p;
            while i < b.len()
                && !matches!(b[i], b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t')
            {
                i += 1;
            }
            Ok(i)
        }
    }
}

fn find_json_key(b: &[u8], start: usize, key: &str) -> Option<usize> {
    let needle = format!("\"{key}\"");
    let nb = needle.as_bytes();
    let mut i = start;
    while i + nb.len() < b.len() {
        if &b[i..i + nb.len()] == nb {
            let p = skip_ws(b, i + nb.len());
            if p < b.len() && b[p] == b':' {
                return Some(p + 1);
            }
        }
        i += 1;
    }
    None
}

fn parse_obj_u32(obj: &[u8], key: &str) -> Option<u32> {
    let pos = find_json_key(obj, 0, key)?;
    let p = skip_ws(obj, pos);
    parse_json_u32(obj, p).ok().map(|(v, _)| v)
}

fn parse_obj_string(obj: &[u8], key: &str) -> Option<String> {
    let pos = find_json_key(obj, 0, key)?;
    let p = skip_ws(obj, pos);
    parse_json_string(obj, p).ok().map(|(s, _)| s)
}

fn parse_obj_bool(obj: &[u8], key: &str) -> Option<bool> {
    let pos = find_json_key(obj, 0, key)?;
    let p = skip_ws(obj, pos);
    if obj[p..].starts_with(b"true") {
        Some(true)
    } else if obj[p..].starts_with(b"false") {
        Some(false)
    } else {
        None
    }
}
