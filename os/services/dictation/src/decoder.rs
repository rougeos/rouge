// SPDX-License-Identifier: GPL-3.0-only
//! Pure-Rust N-layer GQA Transformer decoder loaded exclusively from verified
//! packed FP16 `CAD2` weight bytes (no ONNX parser, no runtime file re-open).

use crate::math::{
    apply_rope_vec, dot_f32, f16_to_f32, linear_f16, rms_norm_inplace, rms_norm_vec, silu,
    softmax_inplace,
};

pub const CAD2_MAGIC: [u8; 4] = *b"CAD2";
pub const CAD2_VERSION: u32 = 1;
pub const RMS_NORM_EPS: f32 = 2.441_406_3e-10;
pub const ROPE_THETA: f32 = 10_000.0;
const MAX_T_ENC: usize = 16_384;
const MAX_NEW_TOKENS: usize = 4_096;

#[derive(Debug, Clone)]
pub struct DecoderConfig {
    pub num_layers: usize,
    pub vocab_size: usize,
    pub hidden_size: usize,
    pub enc_proj_size: usize,
    pub num_heads: usize,
    pub num_kv_heads: usize,
    pub head_dim: usize,
    pub intermediate_size: usize,
}

#[derive(Debug, Clone)]
pub struct DecoderLayerWeights {
    pub input_ln: Vec<f32>,
    pub post_attn_ln: Vec<f32>,
    pub final_ln: Vec<f32>,
    pub self_q_norm: Vec<f32>,
    pub self_k_norm: Vec<f32>,
    pub enc_q_norm: Vec<f32>,
    pub enc_k_norm: Vec<f32>,
    pub enc_k_proj: Vec<u16>,
    pub enc_v_proj: Vec<u16>,
    pub self_q_proj: Vec<u16>,
    pub self_k_proj: Vec<u16>,
    pub self_v_proj: Vec<u16>,
    pub self_o_proj: Vec<u16>,
    pub enc_q_proj: Vec<u16>,
    pub enc_o_proj: Vec<u16>,
    pub mlp_gate_proj: Vec<u16>,
    pub mlp_up_proj: Vec<u16>,
    pub mlp_down_proj: Vec<u16>,
}

#[derive(Debug, Clone)]
pub struct DecoderModel {
    pub cfg: DecoderConfig,
    pub embed_tokens: Vec<u16>,
    pub final_norm: Vec<f32>,
    pub layers: Vec<DecoderLayerWeights>,
}

impl DecoderModel {
    pub fn from_packed_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 64 || bytes[0..4] != CAD2_MAGIC {
            return Err("not a valid CAD2 decoder pack".into());
        }
        let ru32 = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let ver = ru32(4);
        if ver != CAD2_VERSION {
            return Err(format!("unsupported CAD2 version {ver}"));
        }
        let cfg = DecoderConfig {
            num_layers: ru32(8) as usize,
            vocab_size: ru32(12) as usize,
            hidden_size: ru32(16) as usize,
            enc_proj_size: ru32(20) as usize,
            num_heads: ru32(24) as usize,
            num_kv_heads: ru32(28) as usize,
            head_dim: ru32(32) as usize,
            intermediate_size: ru32(36) as usize,
        };

        if cfg.num_layers == 0
            || cfg.num_layers > 32
            || cfg.vocab_size == 0
            || cfg.hidden_size == 0
            || cfg.enc_proj_size == 0
            || cfg.num_heads == 0
            || cfg.num_kv_heads == 0
            || cfg.head_dim == 0
            || cfg.head_dim % 2 != 0
            || cfg.intermediate_size == 0
            || cfg.num_heads % cfg.num_kv_heads != 0
            || cfg.num_heads.checked_mul(cfg.head_dim) != Some(cfg.hidden_size)
        {
            return Err("invalid CAD2 header dimensions".into());
        }

        let mut pos = 64usize;
        let read_f32s = |pos: &mut usize, n: usize| -> Result<Vec<f32>, String> {
            let byte_len = n.checked_mul(4).ok_or("CAD2 f32 size overflow")?;
            let end = pos.checked_add(byte_len).ok_or("CAD2 offset overflow")?;
            if end > bytes.len() {
                return Err("unexpected EOF reading f32 weights from CAD2".into());
            }
            let out: Vec<f32> = bytes[*pos..end]
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            *pos = end;
            Ok(out)
        };
        let read_u16s = |pos: &mut usize, n: usize| -> Result<Vec<u16>, String> {
            let byte_len = n.checked_mul(2).ok_or("CAD2 f16 size overflow")?;
            let end = pos.checked_add(byte_len).ok_or("CAD2 offset overflow")?;
            if end > bytes.len() {
                return Err("unexpected EOF reading f16 weights from CAD2".into());
            }
            let out: Vec<u16> = bytes[*pos..end]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            *pos = end;
            Ok(out)
        };

        let h = cfg.hidden_size;
        let ep = cfg.enc_proj_size;
        let hd = cfg.head_dim;
        let kv = cfg.num_kv_heads.checked_mul(hd).ok_or("CAD2 kv overflow")?;
        let inter = cfg.intermediate_size;

        let embed_len = cfg.vocab_size.checked_mul(h).ok_or("CAD2 embed overflow")?;
        let embed_tokens = read_u16s(&mut pos, embed_len)?;
        let final_norm = read_f32s(&mut pos, h)?;

        let h_ep = h.checked_mul(ep).ok_or("CAD2 overflow")?;
        let h_h = h.checked_mul(h).ok_or("CAD2 overflow")?;
        let kv_h = kv.checked_mul(h).ok_or("CAD2 overflow")?;
        let inter_h = inter.checked_mul(h).ok_or("CAD2 overflow")?;

        let mut layers = Vec::with_capacity(cfg.num_layers);
        for _ in 0..cfg.num_layers {
            layers.push(DecoderLayerWeights {
                input_ln: read_f32s(&mut pos, h)?,
                post_attn_ln: read_f32s(&mut pos, h)?,
                final_ln: read_f32s(&mut pos, h)?,
                self_q_norm: read_f32s(&mut pos, hd)?,
                self_k_norm: read_f32s(&mut pos, hd)?,
                enc_q_norm: read_f32s(&mut pos, hd)?,
                enc_k_norm: read_f32s(&mut pos, hd)?,
                enc_k_proj: read_u16s(&mut pos, h_ep)?,
                enc_v_proj: read_u16s(&mut pos, h_ep)?,
                self_q_proj: read_u16s(&mut pos, h_h)?,
                self_k_proj: read_u16s(&mut pos, kv_h)?,
                self_v_proj: read_u16s(&mut pos, kv_h)?,
                self_o_proj: read_u16s(&mut pos, h_h)?,
                enc_q_proj: read_u16s(&mut pos, h_h)?,
                enc_o_proj: read_u16s(&mut pos, h_h)?,
                mlp_gate_proj: read_u16s(&mut pos, inter_h)?,
                mlp_up_proj: read_u16s(&mut pos, inter_h)?,
                mlp_down_proj: read_u16s(&mut pos, inter_h)?,
            });
        }

        if pos != bytes.len() {
            return Err(format!(
                "CAD2 size mismatch: consumed {pos} bytes, buffer has {} bytes",
                bytes.len()
            ));
        }

        Ok(Self {
            cfg,
            embed_tokens,
            final_norm,
            layers,
        })
    }

    pub fn greedy_decode(
        &self,
        encoder_hidden_states: &[f32],
        t_enc: usize,
        prompt_ids: &[u32],
        max_new_tokens: usize,
        threads: usize,
    ) -> Result<Vec<u32>, String> {
        self.greedy_decode_with_eos(
            encoder_hidden_states,
            t_enc,
            prompt_ids,
            max_new_tokens,
            threads,
            3,
        )
    }

    pub fn greedy_decode_with_eos(
        &self,
        encoder_hidden_states: &[f32],
        t_enc: usize,
        prompt_ids: &[u32],
        max_new_tokens: usize,
        threads: usize,
        eos_token_id: u32,
    ) -> Result<Vec<u32>, String> {
        let c = &self.cfg;
        if t_enc == 0 || t_enc > MAX_T_ENC {
            return Err("t_enc out of bounds".into());
        }
        let expected_enc = t_enc
            .checked_mul(c.enc_proj_size)
            .ok_or_else(|| "encoder shape overflow".to_string())?;
        if encoder_hidden_states.len() != expected_enc {
            return Err("encoder_hidden_states shape mismatch".into());
        }
        if prompt_ids.is_empty() {
            return Err("prompt_ids cannot be empty".into());
        }
        if max_new_tokens > MAX_NEW_TOKENS {
            return Err("max_new_tokens exceeds limit".into());
        }
        if (eos_token_id as usize) >= c.vocab_size {
            return Err("eos_token_id out of range".into());
        }
        if max_new_tokens == 0 {
            return Ok(Vec::new());
        }

        let proj_len = t_enc
            .checked_mul(c.hidden_size)
            .ok_or_else(|| "proj_buf size overflow".to_string())?;
        let cross_cache_len = c
            .num_heads
            .checked_mul(t_enc)
            .and_then(|v| v.checked_mul(c.head_dim))
            .ok_or_else(|| "cross KV cache size overflow".to_string())?;

        let mut cross_k: Vec<Vec<f32>> = Vec::with_capacity(c.num_layers);
        let mut cross_v: Vec<Vec<f32>> = Vec::with_capacity(c.num_layers);
        let mut proj_buf = vec![0.0f32; proj_len];

        for l in &self.layers {
            linear_f16(
                encoder_hidden_states,
                &l.enc_k_proj,
                t_enc,
                c.enc_proj_size,
                c.hidden_size,
                &mut proj_buf,
                threads,
            );
            let mut k_cache = vec![0.0f32; cross_cache_len];
            for t in 0..t_enc {
                for h in 0..c.num_heads {
                    let src = &proj_buf[t * c.hidden_size + h * c.head_dim
                        ..t * c.hidden_size + (h + 1) * c.head_dim];
                    let dst = &mut k_cache[(h * t_enc + t) * c.head_dim
                        ..(h * t_enc + t + 1) * c.head_dim];
                    rms_norm_vec(src, &l.enc_k_norm, RMS_NORM_EPS, dst);
                }
            }
            cross_k.push(k_cache);

            linear_f16(
                encoder_hidden_states,
                &l.enc_v_proj,
                t_enc,
                c.enc_proj_size,
                c.hidden_size,
                &mut proj_buf,
                threads,
            );
            let mut v_cache = vec![0.0f32; cross_cache_len];
            for t in 0..t_enc {
                for h in 0..c.num_heads {
                    let src = &proj_buf[t * c.hidden_size + h * c.head_dim
                        ..t * c.hidden_size + (h + 1) * c.head_dim];
                    let dst = &mut v_cache[(h * t_enc + t) * c.head_dim
                        ..(h * t_enc + t + 1) * c.head_dim];
                    dst.copy_from_slice(src);
                }
            }
            cross_v.push(v_cache);
        }

        let max_seq = prompt_ids
            .len()
            .checked_add(max_new_tokens)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(|| "max_seq overflow".to_string())?;
        let self_kv_len = c
            .num_kv_heads
            .checked_mul(max_seq)
            .and_then(|v| v.checked_mul(c.head_dim))
            .ok_or_else(|| "self KV cache size overflow".to_string())?;
        let mut self_k: Vec<Vec<f32>> = (0..c.num_layers)
            .map(|_| vec![0.0f32; self_kv_len])
            .collect();
        let mut self_v: Vec<Vec<f32>> = (0..c.num_layers)
            .map(|_| vec![0.0f32; self_kv_len])
            .collect();

        let mut hidden = vec![0.0f32; c.hidden_size];
        let mut norm_buf = vec![0.0f32; c.hidden_size];
        let mut q_buf = vec![0.0f32; c.hidden_size];
        let mut k_buf = vec![0.0f32; c.num_kv_heads * c.head_dim];
        let mut v_buf = vec![0.0f32; c.num_kv_heads * c.head_dim];
        let mut attn_out = vec![0.0f32; c.hidden_size];
        let mut proj_out = vec![0.0f32; c.hidden_size];
        let mut gate_buf = vec![0.0f32; c.intermediate_size];
        let mut up_buf = vec![0.0f32; c.intermediate_size];
        let mut logits = vec![0.0f32; c.vocab_size];
        let mut scores_self = vec![0.0f32; max_seq];
        let mut scores_cross = vec![0.0f32; t_enc];

        let scale = 1.0f32 / (c.head_dim as f32).sqrt();
        let kv_group = c.num_heads / c.num_kv_heads;

        let mut forward_one_token =
            |token_id: u32, pos: usize, compute_logits: bool| -> Result<u32, String> {
                let tid = token_id as usize;
                if tid >= c.vocab_size {
                    return Err("token id out of range".into());
                }
                let emb_row = &self.embed_tokens[tid * c.hidden_size..(tid + 1) * c.hidden_size];
                for i in 0..c.hidden_size {
                    hidden[i] = f16_to_f32(emb_row[i]);
                }

                let cur_len = pos + 1;
                for (li, l) in self.layers.iter().enumerate() {
                    rms_norm_vec(&hidden, &l.input_ln, RMS_NORM_EPS, &mut norm_buf);
                    linear_f16(&norm_buf, &l.self_q_proj, 1, c.hidden_size, c.hidden_size, &mut q_buf, threads);
                    linear_f16(
                        &norm_buf,
                        &l.self_k_proj,
                        1,
                        c.hidden_size,
                        c.num_kv_heads * c.head_dim,
                        &mut k_buf,
                        threads,
                    );
                    linear_f16(
                        &norm_buf,
                        &l.self_v_proj,
                        1,
                        c.hidden_size,
                        c.num_kv_heads * c.head_dim,
                        &mut v_buf,
                        threads,
                    );

                    for kvh in 0..c.num_kv_heads {
                        let ks = &mut k_buf[kvh * c.head_dim..(kvh + 1) * c.head_dim];
                        rms_norm_inplace(ks, &l.self_k_norm, RMS_NORM_EPS);
                        apply_rope_vec(ks, pos, ROPE_THETA);
                        let dst_k = &mut self_k[li][(kvh * max_seq + pos) * c.head_dim
                            ..(kvh * max_seq + pos + 1) * c.head_dim];
                        dst_k.copy_from_slice(ks);

                        let vs = &v_buf[kvh * c.head_dim..(kvh + 1) * c.head_dim];
                        let dst_v = &mut self_v[li][(kvh * max_seq + pos) * c.head_dim
                            ..(kvh * max_seq + pos + 1) * c.head_dim];
                        dst_v.copy_from_slice(vs);
                    }

                    for h in 0..c.num_heads {
                        let qh = &mut q_buf[h * c.head_dim..(h + 1) * c.head_dim];
                        rms_norm_inplace(qh, &l.self_q_norm, RMS_NORM_EPS);
                        apply_rope_vec(qh, pos, ROPE_THETA);

                        let kvh = h / kv_group;
                        let k_base = kvh * max_seq * c.head_dim;
                        for (t, score) in scores_self.iter_mut().enumerate().take(cur_len) {
                            let kt = &self_k[li]
                                [k_base + t * c.head_dim..k_base + (t + 1) * c.head_dim];
                            *score = dot_f32(qh, kt) * scale;
                        }
                        softmax_inplace(&mut scores_self[..cur_len]);

                        let oh = &mut attn_out[h * c.head_dim..(h + 1) * c.head_dim];
                        oh.fill(0.0);
                        let v_base = kvh * max_seq * c.head_dim;
                        for (t, &w) in scores_self.iter().enumerate().take(cur_len) {
                            let vt = &self_v[li]
                                [v_base + t * c.head_dim..v_base + (t + 1) * c.head_dim];
                            for d in 0..c.head_dim {
                                oh[d] += w * vt[d];
                            }
                        }
                    }

                    linear_f16(&attn_out, &l.self_o_proj, 1, c.hidden_size, c.hidden_size, &mut proj_out, threads);
                    for i in 0..c.hidden_size {
                        hidden[i] += proj_out[i];
                    }

                    rms_norm_vec(&hidden, &l.post_attn_ln, RMS_NORM_EPS, &mut norm_buf);
                    linear_f16(&norm_buf, &l.enc_q_proj, 1, c.hidden_size, c.hidden_size, &mut q_buf, threads);

                    for h in 0..c.num_heads {
                        let qh = &mut q_buf[h * c.head_dim..(h + 1) * c.head_dim];
                        rms_norm_inplace(qh, &l.enc_q_norm, RMS_NORM_EPS);

                        let k_base = h * t_enc * c.head_dim;
                        for (t, score) in scores_cross.iter_mut().enumerate().take(t_enc) {
                            let kt = &cross_k[li]
                                [k_base + t * c.head_dim..k_base + (t + 1) * c.head_dim];
                            *score = dot_f32(qh, kt) * scale;
                        }
                        softmax_inplace(&mut scores_cross[..t_enc]);

                        let oh = &mut attn_out[h * c.head_dim..(h + 1) * c.head_dim];
                        oh.fill(0.0);
                        let v_base = h * t_enc * c.head_dim;
                        for (t, &w) in scores_cross.iter().enumerate().take(t_enc) {
                            let vt = &cross_v[li]
                                [v_base + t * c.head_dim..v_base + (t + 1) * c.head_dim];
                            for d in 0..c.head_dim {
                                oh[d] += w * vt[d];
                            }
                        }
                    }

                    linear_f16(&attn_out, &l.enc_o_proj, 1, c.hidden_size, c.hidden_size, &mut proj_out, threads);
                    for i in 0..c.hidden_size {
                        hidden[i] += proj_out[i];
                    }

                    rms_norm_vec(&hidden, &l.final_ln, RMS_NORM_EPS, &mut norm_buf);
                    linear_f16(
                        &norm_buf,
                        &l.mlp_gate_proj,
                        1,
                        c.hidden_size,
                        c.intermediate_size,
                        &mut gate_buf,
                        threads,
                    );
                    linear_f16(
                        &norm_buf,
                        &l.mlp_up_proj,
                        1,
                        c.hidden_size,
                        c.intermediate_size,
                        &mut up_buf,
                        threads,
                    );
                    for i in 0..c.intermediate_size {
                        gate_buf[i] = silu(gate_buf[i]) * up_buf[i];
                    }
                    linear_f16(
                        &gate_buf,
                        &l.mlp_down_proj,
                        1,
                        c.intermediate_size,
                        c.hidden_size,
                        &mut proj_out,
                        threads,
                    );
                    for i in 0..c.hidden_size {
                        hidden[i] += proj_out[i];
                    }
                }

                if !compute_logits {
                    return Ok(0);
                }

                rms_norm_vec(&hidden, &self.final_norm, RMS_NORM_EPS, &mut norm_buf);
                linear_f16(
                    &norm_buf,
                    &self.embed_tokens,
                    1,
                    c.hidden_size,
                    c.vocab_size,
                    &mut logits,
                    threads,
                );

                let mut best_id: Option<u32> = None;
                let mut best_val = f32::NEG_INFINITY;
                for (i, &v) in logits.iter().enumerate() {
                    if v.is_finite() && (best_id.is_none() || v > best_val) {
                        best_val = v;
                        best_id = Some(i as u32);
                    }
                }
                best_id.ok_or_else(|| "decoder produced non-finite logits".to_string())
            };

        let mut next_tok = 0u32;
        for (pos, &pid) in prompt_ids.iter().enumerate() {
            let is_last = pos + 1 == prompt_ids.len();
            next_tok = forward_one_token(pid, pos, is_last)?;
        }

        let mut generated = Vec::new();
        let mut pos = prompt_ids.len();
        let mut saw_eos = false;
        for step in 0..max_new_tokens {
            generated.push(next_tok);
            if next_tok == eos_token_id {
                saw_eos = true;
                break;
            }
            if step + 1 == max_new_tokens {
                break;
            }
            next_tok = forward_one_token(next_tok, pos, true)?;
            pos += 1;
        }

        if !saw_eos {
            return Err("decode_limit".into());
        }

        Ok(generated)
    }
}
