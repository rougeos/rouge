// SPDX-License-Identifier: GPL-3.0-only
//! Zero-dependency BPE tokenizer decoder loaded exclusively from a verified
//! `tokenizer.json` byte slice using our strict RFC 8259 JSON parser
//! (SentencePiece-style `▁` metaspace and `<0xNN>` byte fallback).

use crate::json;
use std::collections::{HashMap, HashSet};

const MAX_VOCAB_ID: usize = 512_000;

/// Built-in allowlist of language codes supported by Cohere Transcribe models.
/// Control tokens (e.g. `endoftranscript`, `nopnc`, `startofcontext`) are
/// strictly excluded so callers cannot inject special tokens via `language`.
pub const SUPPORTED_LANGUAGES: &[&str] = &[
    "en", "fr", "de", "es", "it", "pt", "nl", "pl", "el", "ar", "ja", "zh", "vi", "ko", "auto",
];

/// Validate a manifest-declared language tag: strictly 2..=5 lowercase ASCII
/// letters (or `"auto"`), preventing control-token names in manifests.
pub fn is_safe_language_tag(lang: &str) -> bool {
    (2..=5).contains(&lang.len()) && lang.bytes().all(|b| b.is_ascii_lowercase())
}

/// Check whether `lang` is allowed by either the manifest's explicit
/// `supported_languages` list or the built-in Cohere Transcribe allowlist.
pub fn is_allowed_language(lang: &str, manifest_allowed: Option<&[String]>) -> bool {
    match manifest_allowed {
        Some(list) => list.iter().any(|s| s == lang),
        None => SUPPORTED_LANGUAGES.contains(&lang),
    }
}

#[derive(Debug, Clone)]
pub struct Tokenizer {
    pub id_to_token: Vec<Option<String>>,
    pub token_to_id: HashMap<String, u32>,
    pub special_ids: HashSet<u32>,
    pub eos_token_id: u32,
}

impl Tokenizer {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        Self::from_bytes_with_eos(bytes, None)
    }

    pub fn from_bytes_with_eos(bytes: &[u8], manifest_eos: Option<u32>) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|_| "tokenizer.json is not valid UTF-8")?;
        let root = json::parse(text).map_err(|_| "tokenizer.json is not valid JSON")?;
        root.as_object()
            .map_err(|_| "tokenizer.json root must be a JSON object")?;

        let mut special_ids = HashSet::new();
        let mut token_to_id: HashMap<String, u32> = HashMap::new();
        let mut id_map: HashMap<u32, String> = HashMap::new();
        let mut max_id = 0usize;

        let mut insert_pair = |tok: String, id: u32| -> Result<(), String> {
            if (id as usize) > MAX_VOCAB_ID {
                return Err("tokenizer id exceeds limit".into());
            }
            if let Some(existing_tok) = id_map.get(&id) {
                if existing_tok != &tok {
                    return Err("conflicting duplicate tokenizer id".into());
                }
            } else {
                id_map.insert(id, tok.clone());
            }
            if let Some(&existing_id) = token_to_id.get(&tok) {
                if existing_id != id {
                    return Err("conflicting duplicate tokenizer token".into());
                }
            } else {
                token_to_id.insert(tok, id);
            }
            max_id = max_id.max(id as usize);
            Ok(())
        };

        if let Some(added_val) = root
            .get_opt("added_tokens")
            .map_err(|_| "invalid tokenizer.json root")?
        {
            let arr = added_val
                .as_array()
                .map_err(|_| "tokenizer.json added_tokens must be an array")?;
            for item in arr {
                item.as_object()
                    .map_err(|_| "tokenizer.json added_tokens entry must be an object")?;
                let id = item
                    .get_u32("id")
                    .map_err(|_| "tokenizer.json added_tokens missing u32 id")?;
                let content = item
                    .get_str("content")
                    .map_err(|_| "tokenizer.json added_tokens missing string content")?;
                let is_special = match item.get_opt("special").map_err(|_| "invalid special")? {
                    Some(v) => v
                        .as_bool()
                        .map_err(|_| "tokenizer.json added_tokens special must be bool")?,
                    None => false,
                };
                insert_pair(content.to_string(), id)?;
                if is_special {
                    special_ids.insert(id);
                }
            }
        }

        let model = root
            .get("model")
            .map_err(|_| "tokenizer.json missing 'model'")?;
        let vocab = model
            .get("vocab")
            .map_err(|_| "tokenizer.json missing 'model.vocab'")?;
        let vocab_entries = vocab
            .as_object()
            .map_err(|_| "tokenizer.json model.vocab must be a JSON object")?;
        if vocab_entries.is_empty() {
            return Err("tokenizer.json model.vocab is empty".into());
        }
        for (tok, val) in vocab_entries {
            let raw = val
                .as_number_str()
                .map_err(|_| "tokenizer.json vocab id must be an integer")?;
            if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
                return Err("tokenizer.json vocab id must be an unsigned integer".into());
            }
            let id = raw
                .parse::<u32>()
                .map_err(|_| "tokenizer.json vocab id overflow")?;
            insert_pair(tok.clone(), id)?;
        }

        let mut id_to_token = vec![None; max_id + 1];
        for (id, tok) in id_map {
            id_to_token[id as usize] = Some(tok);
        }

        let eos_token_id = if let Some(eos) = manifest_eos {
            if (eos as usize) >= id_to_token.len() || id_to_token[eos as usize].is_none() {
                return Err("manifest eos_token_id not found in tokenizer".into());
            }
            eos
        } else if let Some(&id) = token_to_id
            .get("<|endoftext|>")
            .or_else(|| token_to_id.get("<|endoftranscript|>"))
            .or_else(|| token_to_id.get("<|eos|>"))
        {
            id
        } else {
            return Err("tokenizer.json missing EOS token".into());
        };
        special_ids.insert(eos_token_id);

        Ok(Self {
            id_to_token,
            token_to_id,
            special_ids,
            eos_token_id,
        })
    }

    pub fn token_id(&self, token: &str) -> Result<u32, String> {
        self.token_to_id
            .get(token)
            .copied()
            .ok_or_else(|| "required token not found in tokenizer".to_string())
    }

    pub fn build_prompt(&self, lang: &str, mode: &str, pnc: bool) -> Result<Vec<u32>, String> {
        self.build_prompt_with_languages(lang, mode, pnc, None)
    }

    pub fn build_prompt_with_languages(
        &self,
        lang: &str,
        mode: &str,
        pnc: bool,
        allowed_languages: Option<&[String]>,
    ) -> Result<Vec<u32>, String> {
        if !is_allowed_language(lang, allowed_languages) {
            return Err("unsupported language".into());
        }
        let pnc_tok = if pnc { "<|pnc|>" } else { "<|nopnc|>" };
        let mode_tok = match mode {
            "verbatim" => "<|verbatim|>",
            "clean" => "<|clean|>",
            _ => return Err("unsupported transcript mode".into()),
        };
        let lang_tok = if lang == "auto" {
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

    /// Decode token IDs, returning an error if any generated token ID is absent
    /// from the tokenizer vocabulary rather than silently dropping content.
    pub fn decode_checked(
        &self,
        ids: &[u32],
        skip_special_tokens: bool,
    ) -> Result<String, &'static str> {
        let mut raw_bytes: Vec<u8> = Vec::new();
        for &id in ids {
            if skip_special_tokens && self.special_ids.contains(&id) {
                continue;
            }
            let Some(Some(tok)) = self.id_to_token.get(id as usize) else {
                return Err("unknown_token_id");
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
        Ok(s.strip_prefix(' ').unwrap_or(&s).to_string())
    }

    pub fn decode(&self, ids: &[u32], skip_special_tokens: bool) -> String {
        self.decode_checked(ids, skip_special_tokens)
            .unwrap_or_default()
    }
}
