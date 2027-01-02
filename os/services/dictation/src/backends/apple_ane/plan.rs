// SPDX-License-Identifier: GPL-3.0-only
//! Strict `ane_bundle_v1` `plan.json` + `host_consts.bin` parser, dense FP16
//! NCHW / `seq_packed` tensor packer/unpacker, and memory-bounded multi-subgraph
//! DAG executor.

use crate::accel::AccelError;
use crate::backends::apple_ane::anec::{
    parse_anec_header, AnecHeader, ANEC_FIRST_IO_SLOT, ANEC_TILE_COUNT, BAR_ROLE_INPUT,
    BAR_ROLE_OUTPUT,
};
use crate::json::{self, JsonValue};
use crate::math::{f16_to_f32, f32_to_f16};
use crate::mel::N_MELS;
use crate::models::{load_verified_file, ModelError, ModelManifest};
use std::collections::{HashMap, HashSet};
use std::os::fd::BorrowedFd;

pub const PLAN_SCHEMA_VERSION: &str = "ane_bundle_v1";
pub const MAX_PLAN_JSON_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_PLAN_STEPS: usize = 128;
pub const MAX_HOST_CONSTS_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_HOST_CONST_ENTRIES: usize = 256;
pub const MAX_LIVE_TENSOR_BYTES: usize = 128 << 20;
pub const MAX_STEP_SURFACES: usize = ANEC_TILE_COUNT - ANEC_FIRST_IO_SLOT;
pub const MAX_TENSOR_ELEMS: usize = 16_777_216;
pub const MAX_TENSOR_NAME_LEN: usize = 256;
pub const MAX_TENSOR_RANK: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageKind {
    Nchw,
    SeqPacked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoTensorSpec {
    pub name: String,
    pub shape: Vec<usize>,
    pub elems: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostConstSpec {
    pub name: String,
    pub shape: Vec<usize>,
    pub offset: usize,
    pub bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceSpec {
    pub name: String,
    pub bar_slot: u8,
    pub logical_shape: Vec<usize>,
    pub nchw: [usize; 4],
    pub elems: usize,
    pub storage: StorageKind,
}

impl SurfaceSpec {
    pub fn logical_fp16_bytes(&self) -> usize {
        self.elems * 2
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AneStep {
    pub id: u32,
    pub anec: String,
    pub inputs: Vec<SurfaceSpec>,
    pub outputs: Vec<SurfaceSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundlePlan {
    pub frames: usize,
    pub input: IoTensorSpec,
    pub output: IoTensorSpec,
    pub host_consts: Vec<HostConstSpec>,
    pub steps: Vec<AneStep>,
}

impl BundlePlan {
    /// Extract validated `(frames, dim)` from `self.output.shape` (`[1, T, D]` or `[T, D]`).
    pub fn output_frames_dim(&self) -> Result<(usize, usize), AccelError> {
        match self.output.shape.as_slice() {
            [1, t, d] => Ok((*t, *d)),
            [t, d] => Ok((*t, *d)),
            _ => Err(AccelError::ModelInvalid("plan_output_shape")),
        }
    }
}

fn checked_shape_elems(shape: &[usize]) -> Result<usize, AccelError> {
    let mut elems = 1usize;
    for &d in shape {
        if d == 0 {
            return Err(AccelError::ModelInvalid("plan_zero_dim"));
        }
        elems = elems
            .checked_mul(d)
            .ok_or(AccelError::ModelInvalid("plan_shape_overflow"))?;
        if elems > MAX_TENSOR_ELEMS {
            return Err(AccelError::ModelInvalid("plan_tensor_too_large"));
        }
    }
    Ok(elems)
}

fn parse_dim_u64(v: &JsonValue) -> Result<usize, AccelError> {
    let raw = v
        .as_number_str()
        .map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AccelError::ModelInvalid("plan_shape"));
    }
    let val = raw
        .parse::<u64>()
        .map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
    let dim = usize::try_from(val).map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
    if dim == 0 {
        return Err(AccelError::ModelInvalid("plan_zero_dim"));
    }
    Ok(dim)
}

fn parse_shape_array(arr: &[JsonValue], allow_scalar: bool) -> Result<(Vec<usize>, usize), AccelError> {
    if (!allow_scalar && arr.is_empty()) || arr.len() > MAX_TENSOR_RANK {
        return Err(AccelError::ModelInvalid("plan_shape"));
    }
    let mut dims = Vec::with_capacity(arr.len());
    for item in arr {
        dims.push(parse_dim_u64(item)?);
    }
    let elems = checked_shape_elems(&dims)?;
    Ok((dims, elems))
}

fn parse_nchw_array(arr: &[JsonValue]) -> Result<([usize; 4], usize), AccelError> {
    if arr.len() != 4 {
        return Err(AccelError::ModelInvalid("plan_nchw"));
    }
    let dims = [
        parse_dim_u64(&arr[0])?,
        parse_dim_u64(&arr[1])?,
        parse_dim_u64(&arr[2])?,
        parse_dim_u64(&arr[3])?,
    ];
    let elems = checked_shape_elems(&dims)?;
    Ok((dims, elems))
}

fn parse_tensor_name(v: &JsonValue, key: &str) -> Result<String, AccelError> {
    let name = v
        .get_str(key)
        .map_err(|_| AccelError::ModelInvalid("plan_tensor_name"))?;
    if name.is_empty() || name.len() > MAX_TENSOR_NAME_LEN {
        return Err(AccelError::ModelInvalid("plan_tensor_name"));
    }
    Ok(name.to_string())
}

fn parse_io_spec(v: &JsonValue, ctx: &str) -> Result<IoTensorSpec, AccelError> {
    v.require_known_fields(&["name", "shape", "dtype"], ctx)
        .map_err(|_| AccelError::ModelInvalid("plan_fields"))?;
    let name = parse_tensor_name(v, "name")?;
    if let Some(dt) = v
        .get_opt("dtype")
        .map_err(|_| AccelError::ModelInvalid("plan_fields"))?
    {
        if dt.as_str().ok() != Some("f32") {
            return Err(AccelError::ModelInvalid("plan_dtype"));
        }
    }
    let shape_arr = v
        .get_array("shape")
        .map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
    let (shape, elems) = parse_shape_array(shape_arr, false)?;
    Ok(IoTensorSpec { name, shape, elems })
}

fn validate_surface_mapping(
    logical_shape: &[usize],
    nchw: [usize; 4],
    logical_elems: usize,
    nchw_elems: usize,
    storage: StorageKind,
) -> Result<(), AccelError> {
    if logical_elems != nchw_elems {
        return Err(AccelError::ModelInvalid("plan_surface_shape"));
    }
    let ok = match (logical_shape.len(), storage) {
        (0, StorageKind::Nchw) => nchw == [1, 1, 1, 1],
        (1, StorageKind::Nchw) => nchw == [1, logical_shape[0], 1, 1],
        (2, StorageKind::SeqPacked) => nchw == [1, logical_shape[1], 1, logical_shape[0]],
        (2, StorageKind::Nchw) => {
            let (d0, d1) = (logical_shape[0], logical_shape[1]);
            nchw == [1, 1, d0, d1]
                || nchw == [1, d0, 1, d1]
                || nchw == [1, d0, d1, 1]
                || nchw == [d0, d1, 1, 1]
        }
        (3, StorageKind::SeqPacked) => {
            nchw == [logical_shape[0], logical_shape[2], 1, logical_shape[1]]
        }
        (3, StorageKind::Nchw) => {
            nchw == [logical_shape[0], logical_shape[1], 1, logical_shape[2]]
        }
        (4, StorageKind::Nchw) => {
            nchw == [
                logical_shape[0],
                logical_shape[1],
                logical_shape[2],
                logical_shape[3],
            ]
        }
        _ => false,
    };
    if !ok {
        return Err(AccelError::ModelInvalid("plan_surface_shape"));
    }
    Ok(())
}

fn parse_surface_spec(v: &JsonValue) -> Result<SurfaceSpec, AccelError> {
    v.require_known_fields(
        &["name", "bar_slot", "logical_shape", "nchw", "storage"],
        "plan.surface",
    )
    .map_err(|_| AccelError::ModelInvalid("plan_fields"))?;
    let name = parse_tensor_name(v, "name")?;
    let slot_u32 = v
        .get_u32("bar_slot")
        .map_err(|_| AccelError::ModelInvalid("plan_bar_slot"))?;
    if (slot_u32 as usize) < ANEC_FIRST_IO_SLOT || (slot_u32 as usize) >= ANEC_TILE_COUNT {
        return Err(AccelError::ModelInvalid("plan_bar_slot"));
    }
    let bar_slot = slot_u32 as u8;
    let storage = match v
        .get_str("storage")
        .map_err(|_| AccelError::ModelInvalid("plan_storage"))?
    {
        "nchw" => StorageKind::Nchw,
        "seq_packed" => StorageKind::SeqPacked,
        _ => return Err(AccelError::ModelInvalid("plan_storage")),
    };
    let logical_arr = v
        .get_array("logical_shape")
        .map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
    let (logical_shape, logical_elems) = parse_shape_array(logical_arr, true)?;
    let nchw_arr = v
        .get_array("nchw")
        .map_err(|_| AccelError::ModelInvalid("plan_nchw"))?;
    let (nchw, nchw_elems) = parse_nchw_array(nchw_arr)?;
    validate_surface_mapping(&logical_shape, nchw, logical_elems, nchw_elems, storage)?;

    Ok(SurfaceSpec {
        name,
        bar_slot,
        logical_shape,
        nchw,
        elems: logical_elems,
        storage,
    })
}

/// Strictly parse and validate an `ane_bundle_v1` `plan.json` document against
/// the signed [`ModelManifest`]. Fails closed on any host fallback step,
/// unknown field, out-of-range BAR slot, non-`f32` host constant, or invalid
/// DAG edge.
pub fn parse_bundle_plan(bytes: &[u8], manifest: &ModelManifest) -> Result<BundlePlan, AccelError> {
    if bytes.is_empty() || bytes.len() > MAX_PLAN_JSON_BYTES {
        return Err(AccelError::ModelInvalid("plan_size"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| AccelError::ModelInvalid("plan_utf8"))?;
    let root = json::parse(text).map_err(|_| AccelError::ModelInvalid("plan_json"))?;
    root.require_known_fields(
        &[
            "schema_version",
            "model_name",
            "frames",
            "audio_sec",
            "input",
            "output",
            "stats",
            "host_consts",
            "steps",
        ],
        "plan",
    )
    .map_err(|_| AccelError::ModelInvalid("plan_fields"))?;

    let schema = root
        .get_str("schema_version")
        .map_err(|_| AccelError::ModelInvalid("plan_schema"))?;
    if schema != PLAN_SCHEMA_VERSION {
        return Err(AccelError::ModelInvalid("plan_schema"));
    }

    let frames = root
        .get_u32("frames")
        .map_err(|_| AccelError::ModelInvalid("plan_frames"))? as usize;
    if frames != manifest.mel_frames {
        return Err(AccelError::ModelInvalid("plan_frames_mismatch"));
    }

    let input = parse_io_spec(
        root.get("input")
            .map_err(|_| AccelError::ModelInvalid("plan_input"))?,
        "plan.input",
    )?;
    if input.shape != [1, manifest.mel_frames, N_MELS] {
        return Err(AccelError::ModelInvalid("plan_input_shape"));
    }

    let output = parse_io_spec(
        root.get("output")
            .map_err(|_| AccelError::ModelInvalid("plan_output"))?,
        "plan.output",
    )?;
    let (out_frames, out_dim) = match output.shape.as_slice() {
        [1, t, d] => (*t, *d),
        [t, d] => (*t, *d),
        _ => return Err(AccelError::ModelInvalid("plan_output_shape")),
    };
    if let Some(ef) = manifest.enc_frames {
        if out_frames != ef {
            return Err(AccelError::ModelInvalid("plan_output_shape"));
        }
    }
    if let Some(ed) = manifest.enc_dim {
        if out_dim != ed {
            return Err(AccelError::ModelInvalid("plan_output_shape"));
        }
    }

    let mut available: HashMap<String, Vec<usize>> = HashMap::new();
    available.insert(input.name.clone(), input.shape.clone());

    let mut host_consts = Vec::new();
    if let Some(hc_val) = root
        .get_opt("host_consts")
        .map_err(|_| AccelError::ModelInvalid("plan_fields"))?
    {
        let arr = hc_val
            .as_array()
            .map_err(|_| AccelError::ModelInvalid("plan_host_consts"))?;
        if arr.len() > MAX_HOST_CONST_ENTRIES {
            return Err(AccelError::ModelInvalid("plan_host_consts"));
        }
        host_consts.reserve(arr.len());
        let mut total_hc_bytes = 0usize;
        let mut hc_ranges: Vec<(usize, usize)> = Vec::with_capacity(arr.len());
        for item in arr {
            item.require_known_fields(
                &["name", "dtype", "shape", "offset", "bytes"],
                "plan.host_consts[]",
            )
            .map_err(|_| AccelError::ModelInvalid("plan_fields"))?;
            let name = parse_tensor_name(item, "name")?;
            if available.contains_key(&name) {
                return Err(AccelError::ModelInvalid("plan_duplicate_tensor"));
            }
            let dtype = item
                .get_str("dtype")
                .map_err(|_| AccelError::ModelInvalid("plan_const_dtype"))?;
            if dtype != "f32" {
                return Err(AccelError::ModelInvalid("plan_const_dtype"));
            }
            let shape_arr = item
                .get_array("shape")
                .map_err(|_| AccelError::ModelInvalid("plan_shape"))?;
            let (shape, elems) = parse_shape_array(shape_arr, true)?;
            let offset_u64 = item
                .get_u64("offset")
                .map_err(|_| AccelError::ModelInvalid("plan_const_bounds"))?;
            let bytes_u64 = item
                .get_u64("bytes")
                .map_err(|_| AccelError::ModelInvalid("plan_const_bounds"))?;
            let offset = usize::try_from(offset_u64)
                .map_err(|_| AccelError::ModelInvalid("plan_const_bounds"))?;
            let bytes = usize::try_from(bytes_u64)
                .map_err(|_| AccelError::ModelInvalid("plan_const_bounds"))?;
            if bytes % 4 != 0 || elems.checked_mul(4) != Some(bytes) {
                return Err(AccelError::ModelInvalid("plan_const_bounds"));
            }
            let end = offset
                .checked_add(bytes)
                .ok_or(AccelError::ModelInvalid("plan_const_bounds"))?;
            if end > MAX_HOST_CONSTS_BYTES {
                return Err(AccelError::ModelInvalid("plan_const_bounds"));
            }
            total_hc_bytes = total_hc_bytes
                .checked_add(bytes)
                .ok_or(AccelError::ModelInvalid("plan_const_bounds"))?;
            if total_hc_bytes > MAX_HOST_CONSTS_BYTES {
                return Err(AccelError::ModelInvalid("plan_const_bounds"));
            }
            hc_ranges.push((offset, end));
            available.insert(name.clone(), shape.clone());
            host_consts.push(HostConstSpec {
                name,
                shape,
                offset,
                bytes,
            });
        }
        hc_ranges.sort_unstable();
        for pair in hc_ranges.windows(2) {
            if pair[0].1 > pair[1].0 {
                return Err(AccelError::ModelInvalid("plan_const_overlap"));
            }
        }
    }

    let steps_arr = root
        .get_array("steps")
        .map_err(|_| AccelError::ModelInvalid("plan_steps"))?;
    if steps_arr.is_empty() || steps_arr.len() > MAX_PLAN_STEPS {
        return Err(AccelError::ModelInvalid("plan_steps"));
    }

    let mut step_produced: HashSet<String> = HashSet::new();
    let mut steps = Vec::with_capacity(steps_arr.len());
    for (step_idx, item) in steps_arr.iter().enumerate() {
        let kind = item
            .get_str("kind")
            .map_err(|_| AccelError::ModelInvalid("plan_step_kind"))?;
        if kind != "ane" {
            return Err(AccelError::ModelInvalid("plan_host_step"));
        }
        item.require_known_fields(
            &[
                "kind",
                "id",
                "anec",
                "td_count",
                "td_size",
                "tsk_size",
                "krn_size",
                "sim_td_offset",
                "sim_td_size",
                "sim_td_first_words",
                "ops_summary",
                "inputs",
                "outputs",
            ],
            "plan.steps[]",
        )
        .map_err(|_| AccelError::ModelInvalid("plan_fields"))?;

        let id = match item
            .get_opt("id")
            .map_err(|_| AccelError::ModelInvalid("plan_fields"))?
        {
            Some(_) => item
                .get_u32("id")
                .map_err(|_| AccelError::ModelInvalid("plan_step_id"))?,
            None => step_idx as u32,
        };

        let anec = item
            .get_str("anec")
            .map_err(|_| AccelError::ModelInvalid("plan_unknown_anec"))?;
        if !manifest.encoder_subgraphs.iter().any(|s| s == anec)
            || manifest.file_entry(anec).is_none()
        {
            return Err(AccelError::ModelInvalid("plan_unknown_anec"));
        }

        let in_arr = item
            .get_array("inputs")
            .map_err(|_| AccelError::ModelInvalid("plan_step_io"))?;
        let out_arr = item
            .get_array("outputs")
            .map_err(|_| AccelError::ModelInvalid("plan_step_io"))?;
        if in_arr.is_empty()
            || out_arr.is_empty()
            || in_arr.len() > MAX_STEP_SURFACES
            || out_arr.len() > MAX_STEP_SURFACES
        {
            return Err(AccelError::ModelInvalid("plan_step_io"));
        }

        let mut used_slots = HashSet::with_capacity(in_arr.len() + out_arr.len());
        let mut inputs = Vec::with_capacity(in_arr.len());
        for s in in_arr {
            let spec = parse_surface_spec(s)?;
            if !used_slots.insert(spec.bar_slot) {
                return Err(AccelError::ModelInvalid("plan_bar_slot"));
            }
            let Some(producer_shape) = available.get(&spec.name) else {
                return Err(AccelError::ModelInvalid("plan_missing_input"));
            };
            if producer_shape != &spec.logical_shape {
                return Err(AccelError::ModelInvalid("plan_surface_shape"));
            }
            inputs.push(spec);
        }

        let mut outputs = Vec::with_capacity(out_arr.len());
        for s in out_arr {
            let spec = parse_surface_spec(s)?;
            if !used_slots.insert(spec.bar_slot) {
                return Err(AccelError::ModelInvalid("plan_bar_slot"));
            }
            if available.contains_key(&spec.name) {
                return Err(AccelError::ModelInvalid("plan_duplicate_tensor"));
            }
            available.insert(spec.name.clone(), spec.logical_shape.clone());
            step_produced.insert(spec.name.clone());
            outputs.push(spec);
        }

        steps.push(AneStep {
            id,
            anec: anec.to_string(),
            inputs,
            outputs,
        });
    }

    if !step_produced.contains(&output.name) {
        return Err(AccelError::ModelInvalid("plan_missing_output"));
    }
    let Some(final_shape) = available.get(&output.name) else {
        return Err(AccelError::ModelInvalid("plan_missing_output"));
    };
    if final_shape != &output.shape {
        return Err(AccelError::ModelInvalid("plan_output_shape"));
    }

    Ok(BundlePlan {
        frames,
        input,
        output,
        host_consts,
        steps,
    })
}

/// Validate and decode `f32` host constants from a verified `host_consts.bin`
/// byte slice, enforcing cumulative size and non-overlapping byte ranges.
pub fn parse_host_consts(
    specs: &[HostConstSpec],
    blob: &[u8],
) -> Result<HashMap<String, Vec<f32>>, AccelError> {
    if blob.len() > MAX_HOST_CONSTS_BYTES {
        return Err(AccelError::ModelInvalid("plan_const_bounds"));
    }
    let mut total_bytes = 0usize;
    let mut ranges: Vec<(usize, usize)> = Vec::with_capacity(specs.len());
    for spec in specs {
        let end = spec
            .offset
            .checked_add(spec.bytes)
            .ok_or(AccelError::ModelInvalid("plan_const_bounds"))?;
        if end > blob.len() || spec.bytes % 4 != 0 {
            return Err(AccelError::ModelInvalid("plan_const_bounds"));
        }
        total_bytes = total_bytes
            .checked_add(spec.bytes)
            .ok_or(AccelError::ModelInvalid("plan_const_bounds"))?;
        if total_bytes > MAX_HOST_CONSTS_BYTES {
            return Err(AccelError::ModelInvalid("plan_const_bounds"));
        }
        ranges.push((spec.offset, end));
    }
    ranges.sort_unstable();
    for pair in ranges.windows(2) {
        if pair[0].1 > pair[1].0 {
            return Err(AccelError::ModelInvalid("plan_const_overlap"));
        }
    }

    let mut out = HashMap::with_capacity(specs.len());
    for spec in specs {
        let end = spec.offset + spec.bytes;
        let slice = &blob[spec.offset..end];
        let mut vals = Vec::with_capacity(spec.bytes / 4);
        for chunk in slice.chunks_exact(4) {
            vals.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        out.insert(spec.name.clone(), vals);
    }
    Ok(out)
}

/// Verify that a loaded `.anec` subgraph header's BAR roles and NCHW surface
/// dimensions match the step declared in `plan.json`.
pub fn validate_step_anec_header(step: &AneStep, hdr: &AnecHeader) -> Result<(), AccelError> {
    if hdr.input_slots().len() != step.inputs.len()
        || hdr.output_slots().len() != step.outputs.len()
    {
        return Err(AccelError::ModelInvalid("anec_io_count"));
    }
    for inp in &step.inputs {
        if hdr.bar_roles[usize::from(inp.bar_slot)] != BAR_ROLE_INPUT {
            return Err(AccelError::ModelInvalid("anec_bar_mismatch"));
        }
        let layout = hdr
            .surface_layout(inp.bar_slot)
            .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
        if [layout.n, layout.c, layout.h, layout.w] != inp.nchw
            || layout.logical_bytes != inp.logical_fp16_bytes()
        {
            return Err(AccelError::ModelInvalid("anec_input_shape"));
        }
    }
    for out in &step.outputs {
        if hdr.bar_roles[usize::from(out.bar_slot)] != BAR_ROLE_OUTPUT {
            return Err(AccelError::ModelInvalid("anec_bar_mismatch"));
        }
        let layout = hdr
            .surface_layout(out.bar_slot)
            .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
        if [layout.n, layout.c, layout.h, layout.w] != out.nchw
            || layout.logical_bytes != out.logical_fp16_bytes()
        {
            return Err(AccelError::ModelInvalid("anec_output_shape"));
        }
    }
    Ok(())
}

/// Pack logical FP32 tensor data into dense FP16 `[N, C, H, W]` bytes matching
/// `surf.storage` (`"nchw"` or `"seq_packed"`). DMA row/plane stride padding is
/// applied separately by `pack_fp16_surface` inside `AneDevice::run_anec`.
pub fn pack_f32_to_dense_nchw_fp16(data: &[f32], surf: &SurfaceSpec) -> Result<Vec<u8>, AccelError> {
    if data.len() != surf.elems {
        return Err(AccelError::Failed("pack_shape_mismatch"));
    }
    let mut out = vec![0u8; surf.logical_fp16_bytes()];
    match (surf.logical_shape.len(), surf.storage) {
        (2, StorageKind::SeqPacked) => {
            let (m, c_dim) = (surf.logical_shape[0], surf.logical_shape[1]);
            for mi in 0..m {
                for ci in 0..c_dim {
                    let dst_idx = (ci * m + mi) * 2;
                    let h = f32_to_f16(data[mi * c_dim + ci]).to_le_bytes();
                    out[dst_idx] = h[0];
                    out[dst_idx + 1] = h[1];
                }
            }
        }
        (3, StorageKind::SeqPacked) => {
            let (b, t, c_dim) = (
                surf.logical_shape[0],
                surf.logical_shape[1],
                surf.logical_shape[2],
            );
            for bi in 0..b {
                for ti in 0..t {
                    let src_row = (bi * t + ti) * c_dim;
                    for ci in 0..c_dim {
                        let dst_idx = ((bi * c_dim + ci) * t + ti) * 2;
                        let h = f32_to_f16(data[src_row + ci]).to_le_bytes();
                        out[dst_idx] = h[0];
                        out[dst_idx + 1] = h[1];
                    }
                }
            }
        }
        (_, StorageKind::Nchw) => {
            for (i, &v) in data.iter().enumerate() {
                let h = f32_to_f16(v).to_le_bytes();
                out[i * 2] = h[0];
                out[i * 2 + 1] = h[1];
            }
        }
        _ => return Err(AccelError::ModelInvalid("plan_surface_shape")),
    }
    Ok(out)
}

/// Unpack dense FP16 `[N, C, H, W]` bytes (with DMA stride padding already
/// stripped by `unpack_fp16_surface`) back into logical FP32 tensor order.
pub fn unpack_dense_nchw_fp16_to_f32(
    dense_fp16: &[u8],
    surf: &SurfaceSpec,
) -> Result<Vec<f32>, AccelError> {
    if dense_fp16.len() != surf.logical_fp16_bytes() {
        return Err(AccelError::Failed("accel_output_shape"));
    }
    let read_f16 = |idx: usize| -> f32 {
        let off = idx * 2;
        f16_to_f32(u16::from_le_bytes([dense_fp16[off], dense_fp16[off + 1]]))
    };
    let mut out = vec![0.0f32; surf.elems];
    match (surf.logical_shape.len(), surf.storage) {
        (2, StorageKind::SeqPacked) => {
            let (m, c_dim) = (surf.logical_shape[0], surf.logical_shape[1]);
            for mi in 0..m {
                for ci in 0..c_dim {
                    out[mi * c_dim + ci] = read_f16(ci * m + mi);
                }
            }
        }
        (3, StorageKind::SeqPacked) => {
            let (b, t, c_dim) = (
                surf.logical_shape[0],
                surf.logical_shape[1],
                surf.logical_shape[2],
            );
            for bi in 0..b {
                for ti in 0..t {
                    let dst_row = (bi * t + ti) * c_dim;
                    for ci in 0..c_dim {
                        out[dst_row + ci] = read_f16((bi * c_dim + ci) * t + ti);
                    }
                }
            }
        }
        (_, StorageKind::Nchw) => {
            for (i, slot) in out.iter_mut().enumerate() {
                *slot = read_f16(i);
            }
        }
        _ => return Err(AccelError::ModelInvalid("plan_surface_shape")),
    }
    Ok(out)
}

/// Precompute the final step index that consumes each tensor name so dead
/// intermediate tensors can be evicted immediately after each step.
pub fn compute_last_use_steps(plan: &BundlePlan) -> HashMap<String, usize> {
    let mut last_use: HashMap<String, usize> = HashMap::new();
    for (step_idx, step) in plan.steps.iter().enumerate() {
        for inp in &step.inputs {
            last_use.insert(inp.name.clone(), step_idx);
        }
    }
    last_use.insert(plan.output.name.clone(), usize::MAX);
    last_use
}

/// Stream-load, verify, and execute every ANE step in `plan` in topological
/// order, dropping each `.anec` buffer, packed input buffer, and dead
/// intermediate tensor immediately after each step to bound peak RSS.
pub fn execute_bundle_plan<F>(
    plan: &BundlePlan,
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    mel_data: &[f32],
    host_consts: HashMap<String, Vec<f32>>,
    run_step: F,
) -> Result<Vec<f32>, AccelError>
where
    F: FnMut(&[u8], &[(u8, &[u8])]) -> Result<Vec<(u8, Vec<u8>)>, AccelError>,
{
    execute_bundle_plan_with_observer(
        plan,
        model_dir_fd,
        manifest,
        mel_data,
        host_consts,
        run_step,
        |_, _| {},
    )
}

fn tensor_f32_bytes(v: &[f32]) -> Result<usize, AccelError> {
    v.len()
        .checked_mul(std::mem::size_of::<f32>())
        .ok_or(AccelError::ModelInvalid("plan_live_budget"))
}

fn execute_bundle_plan_with_observer<F, O>(
    plan: &BundlePlan,
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    mel_data: &[f32],
    host_consts: HashMap<String, Vec<f32>>,
    run_step: F,
    on_step_done: O,
) -> Result<Vec<f32>, AccelError>
where
    F: FnMut(&[u8], &[(u8, &[u8])]) -> Result<Vec<(u8, Vec<u8>)>, AccelError>,
    O: FnMut(usize, &HashMap<String, Vec<f32>>),
{
    execute_bundle_plan_with_budget_and_observer(
        plan,
        model_dir_fd,
        manifest,
        mel_data,
        host_consts,
        MAX_LIVE_TENSOR_BYTES,
        run_step,
        on_step_done,
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_bundle_plan_with_budget_and_observer<F, O>(
    plan: &BundlePlan,
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    mel_data: &[f32],
    mut host_consts: HashMap<String, Vec<f32>>,
    max_live_bytes: usize,
    mut run_step: F,
    mut on_step_done: O,
) -> Result<Vec<f32>, AccelError>
where
    F: FnMut(&[u8], &[(u8, &[u8])]) -> Result<Vec<(u8, Vec<u8>)>, AccelError>,
    O: FnMut(usize, &HashMap<String, Vec<f32>>),
{
    if mel_data.len() != plan.input.elems {
        return Err(AccelError::Failed("mel_shape_mismatch"));
    }
    let last_use = compute_last_use_steps(plan);

    // Drop any host_consts not referenced by any step before accounting live RSS.
    host_consts.retain(|name, _| last_use.contains_key(name));
    let mut live_bytes = 0usize;
    for v in host_consts.values() {
        live_bytes = live_bytes
            .checked_add(tensor_f32_bytes(v)?)
            .ok_or(AccelError::ModelInvalid("plan_live_budget"))?;
        if live_bytes > max_live_bytes {
            return Err(AccelError::ModelInvalid("plan_live_budget"));
        }
    }

    let mut live: HashMap<String, Vec<f32>> = HashMap::new();
    // Skip inserting unused input tensor if no step consumes it.
    if last_use.contains_key(&plan.input.name) {
        let input_bytes = tensor_f32_bytes(mel_data)?;
        live_bytes = live_bytes
            .checked_add(input_bytes)
            .ok_or(AccelError::ModelInvalid("plan_live_budget"))?;
        if live_bytes > max_live_bytes {
            return Err(AccelError::ModelInvalid("plan_live_budget"));
        }
        live.insert(plan.input.name.clone(), mel_data.to_vec());
    }

    for (step_idx, step) in plan.steps.iter().enumerate() {
        let anec_bytes =
            load_verified_file(model_dir_fd, manifest, &step.anec).map_err(|e| match e {
                ModelError::NotFound => AccelError::ModelInvalid("not_found"),
                ModelError::Invalid(c) => AccelError::ModelInvalid(c),
            })?;
        let hdr = parse_anec_header(&anec_bytes)
            .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
        validate_step_anec_header(step, &hdr)?;

        let mut packed_inputs: Vec<(u8, Vec<u8>)> = Vec::with_capacity(step.inputs.len());
        for surf in &step.inputs {
            let tensor = live
                .get(&surf.name)
                .or_else(|| host_consts.get(&surf.name))
                .ok_or(AccelError::Failed("missing_tensor"))?;
            let dense = pack_f32_to_dense_nchw_fp16(tensor, surf)?;
            packed_inputs.push((surf.bar_slot, dense));
        }

        // Evict last-use input tensors immediately after packing (before run_step)
        // so dead FP32 intermediates do not coexist with step execution and output allocation.
        for surf in &step.inputs {
            if last_use.get(&surf.name).copied().unwrap_or(0) <= step_idx {
                if let Some(evicted) = live.remove(&surf.name) {
                    live_bytes = live_bytes.saturating_sub(evicted.len() * std::mem::size_of::<f32>());
                }
                if let Some(evicted) = host_consts.remove(&surf.name) {
                    live_bytes = live_bytes.saturating_sub(evicted.len() * std::mem::size_of::<f32>());
                }
            }
        }

        let in_refs: Vec<(u8, &[u8])> = packed_inputs
            .iter()
            .map(|(slot, buf)| (*slot, buf.as_slice()))
            .collect();
        let outputs = run_step(&anec_bytes, &in_refs)?;
        drop(in_refs);
        drop(packed_inputs);
        drop(anec_bytes);

        if outputs.len() != step.outputs.len() {
            return Err(AccelError::Failed("accel_output_count"));
        }
        let mut seen_out_slots = HashSet::with_capacity(step.outputs.len());
        for (slot, raw) in outputs.into_iter() {
            if !seen_out_slots.insert(slot) {
                return Err(AccelError::Failed("accel_output_count"));
            }
            let surf = step
                .outputs
                .iter()
                .find(|s| s.bar_slot == slot)
                .ok_or(AccelError::Failed("accel_no_output"))?;
            if raw.len() != surf.logical_fp16_bytes() {
                return Err(AccelError::Failed("accel_output_shape"));
            }
            if last_use.contains_key(&surf.name) {
                let unpacked = unpack_dense_nchw_fp16_to_f32(&raw, surf)?;
                drop(raw);
                let add_bytes = tensor_f32_bytes(&unpacked)?;
                live_bytes = live_bytes
                    .checked_add(add_bytes)
                    .ok_or(AccelError::ModelInvalid("plan_live_budget"))?;
                if live_bytes > max_live_bytes {
                    return Err(AccelError::ModelInvalid("plan_live_budget"));
                }
                live.insert(surf.name.clone(), unpacked);
            }
        }
        if seen_out_slots.len() != step.outputs.len() {
            return Err(AccelError::Failed("accel_no_output"));
        }

        on_step_done(step_idx, &live);
    }

    let final_out = live
        .remove(&plan.output.name)
        .ok_or(AccelError::Failed("accel_no_output"))?;
    drop(live);
    drop(host_consts);
    Ok(final_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backends::apple_ane::anec::{
        pack_fp16_surface, unpack_fp16_surface, ANEC_HEADER_SIZE, ANEC_MAGIC, ANEC_VERSION,
    };
    use crate::crypto::sha256_hex;
    use crate::test_signing::TestKey;
    use crate::models::{load_pinned_keys, open_model_dir, verify_manifest_in_dir, ManifestFileEntry};
    use std::fs;
    use std::os::fd::AsFd;

    fn dummy_manifest(mel_frames: usize, subgraphs: &[&str], with_hc: bool) -> ModelManifest {
        let mut files: Vec<ManifestFileEntry> = subgraphs
            .iter()
            .map(|s| ManifestFileEntry {
                path: (*s).to_string(),
                sha256: [0u8; 32],
                size: 4160,
                fsverity: None,
            })
            .collect();
        files.push(ManifestFileEntry {
            path: "plan.json".into(),
            sha256: [0u8; 32],
            size: 128,
            fsverity: None,
        });
        if with_hc {
            files.push(ManifestFileEntry {
                path: "host_consts.bin".into(),
                sha256: [0u8; 32],
                size: 16,
                fsverity: None,
            });
        }
        ModelManifest {
            format_version: 1,
            model_id: "test-nano".into(),
            accelerator: "apple-h13".into(),
            mel_frames,
            enc_frames: Some(2),
            enc_dim: Some(4),
            eos_token_id: Some(3),
            supported_languages: Some(vec!["en".into()]),
            encoder_subgraphs: subgraphs.iter().map(|s| (*s).to_string()).collect(),
            plan_json: Some("plan.json".into()),
            host_consts_bin: with_hc.then(|| "host_consts.bin".into()),
            decoder_cad2: "decoder.cad2".into(),
            tokenizer_json: "tokenizer.json".into(),
            files,
        }
    }

    fn align_up(v: usize, align: usize) -> usize {
        (v + align - 1) & !(align - 1)
    }

    fn build_anec_for_surfaces(inputs: &[(u8, [usize; 4])], outputs: &[(u8, [usize; 4])]) -> Vec<u8> {
        let total = ANEC_HEADER_SIZE + 64;
        let mut buf = vec![0u8; total];
        buf[0..4].copy_from_slice(&ANEC_MAGIC);
        buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
        buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
        buf[16..20].copy_from_slice(&16u32.to_le_bytes());
        buf[20..24].copy_from_slice(&1u32.to_le_bytes());
        buf[24..32].copy_from_slice(&32u64.to_le_bytes());
        buf[32..40].copy_from_slice(&32u64.to_le_bytes());
        buf[40..44].copy_from_slice(&(inputs.len() as u32).to_le_bytes());
        buf[44..48].copy_from_slice(&(outputs.len() as u32).to_le_bytes());

        let mut write_slot = |slot: u8, nchw: [usize; 4], role: u8| {
            let s = usize::from(slot);
            let row_stride = align_up(nchw[3] * 2, 64);
            let plane_stride = row_stride * nchw[2];
            let alloc_size = align_up(plane_stride * nchw[1] * nchw[0], 16384);
            buf[0x30 + s * 4..0x30 + (s + 1) * 4]
                .copy_from_slice(&(alloc_size as u32).to_le_bytes());
            let row: [u64; 6] = [
                nchw[0] as u64,
                nchw[1] as u64,
                nchw[2] as u64,
                nchw[3] as u64,
                plane_stride as u64,
                row_stride as u64,
            ];
            for (j, val) in row.iter().enumerate() {
                let off = 0xb0 + (s * 6 + j) * 8;
                buf[off..off + 8].copy_from_slice(&val.to_le_bytes());
            }
            buf[0x6b0 + s] = role;
        };

        for &(slot, nchw) in inputs {
            write_slot(slot, nchw, BAR_ROLE_INPUT);
        }
        for &(slot, nchw) in outputs {
            write_slot(slot, nchw, BAR_ROLE_OUTPUT);
        }
        buf
    }

    #[test]
    fn pack_unpack_roundtrip_seq_packed_and_nchw_with_dma_padding() {
        // 3D seq_packed [1, 3, 4] -> NCHW [1, 4, 1, 3]
        let seq3 = SurfaceSpec {
            name: "mel".into(),
            bar_slot: 5,
            logical_shape: vec![1, 3, 4],
            nchw: [1, 4, 1, 3],
            elems: 12,
            storage: StorageKind::SeqPacked,
        };
        let logical_data: Vec<f32> = (0..12).map(|i| (i as f32) * 0.5 - 2.0).collect();
        let dense = pack_f32_to_dense_nchw_fp16(&logical_data, &seq3).unwrap();
        assert_eq!(dense.len(), 24);
        // Verify exact transpose: dense[ci * 3 + ti] == logical[ti * 4 + ci]
        for ti in 0..3 {
            for ci in 0..4 {
                let off = (ci * 3 + ti) * 2;
                let got = f16_to_f32(u16::from_le_bytes([dense[off], dense[off + 1]]));
                assert_eq!(got, logical_data[ti * 4 + ci]);
            }
        }
        let back = unpack_dense_nchw_fp16_to_f32(&dense, &seq3).unwrap();
        assert_eq!(back, logical_data);

        // 2D seq_packed [3, 4] -> NCHW [1, 4, 1, 3]
        let seq2 = SurfaceSpec {
            name: "mat".into(),
            bar_slot: 5,
            logical_shape: vec![3, 4],
            nchw: [1, 4, 1, 3],
            elems: 12,
            storage: StorageKind::SeqPacked,
        };
        let dense2 = pack_f32_to_dense_nchw_fp16(&logical_data, &seq2).unwrap();
        assert_eq!(dense2, dense);
        assert_eq!(
            unpack_dense_nchw_fp16_to_f32(&dense2, &seq2).unwrap(),
            logical_data
        );

        // 4D NCHW [1, 2, 3, 5] with canonical ANEC v2 [N, C, H, W, plane_stride, row_stride]
        // (row_stride=64, plane_stride=192) round-tripped through pack_fp16_surface / unpack_fp16_surface!
        let nchw4 = SurfaceSpec {
            name: "attn".into(),
            bar_slot: 6,
            logical_shape: vec![1, 2, 3, 5],
            nchw: [1, 2, 3, 5],
            elems: 30,
            storage: StorageKind::Nchw,
        };
        let data4: Vec<f32> = (0..30).map(|i| (i as f32) * 0.25).collect();
        let dense4 = pack_f32_to_dense_nchw_fp16(&data4, &nchw4).unwrap();
        let anec = build_anec_for_surfaces(&[(6, [1, 2, 3, 5])], &[(4, [1, 2, 3, 5])]);
        let hdr = parse_anec_header(&anec).unwrap();
        let layout = hdr.surface_layout(6).unwrap();
        assert_eq!(layout.row_stride_bytes, 64);
        assert_eq!(layout.plane_stride_bytes, 192);
        let mut bo = vec![0xabu8; layout.tile_bytes];
        pack_fp16_surface(&layout, &dense4, &mut bo).unwrap();
        // Verify padding lanes are zeroed and elements sit at plane_stride/row_stride offsets.
        assert_eq!(&bo[10..64], &[0u8; 54]);
        bo[10..64].fill(0xff);
        let stripped = unpack_fp16_surface(&layout, &bo).unwrap();
        let back4 = unpack_dense_nchw_fp16_to_f32(&stripped, &nchw4).unwrap();
        assert_eq!(back4, data4);
    }

    #[test]
    fn parse_plan_rejects_host_steps_bad_consts_bad_slots_and_unknown_fields() {
        let manifest = dummy_manifest(8, &["sg_000.anec"], true);

        // 1. Host fallback step -> ModelInvalid("plan_host_step")
        let host_plan = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "steps": [
    {"kind": "host", "id": 0, "nodes": [], "inputs": [], "outputs": []}
  ]
}"#;
        assert_eq!(
            parse_bundle_plan(host_plan.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_host_step")
        );

        // 2. Non-f32 host_const dtype
        let bad_const_dtype = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "host_consts": [
    {"name": "c0", "dtype": "i64", "shape": [1, 1, 2, 4], "offset": 0, "bytes": 64}
  ],
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;
        assert_eq!(
            parse_bundle_plan(bad_const_dtype.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_const_dtype")
        );

        // 3. Out-of-bounds host_const (bytes mismatch + parse_host_consts bounds)
        let bad_const_bytes = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "host_consts": [
    {"name": "c0", "dtype": "f32", "shape": [1, 1, 2, 4], "offset": 0, "bytes": 16}
  ],
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;
        assert_eq!(
            parse_bundle_plan(bad_const_bytes.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_const_bounds")
        );

        assert_eq!(
            parse_host_consts(
                &[HostConstSpec {
                    name: "c0".into(),
                    shape: vec![1, 1, 2, 4],
                    offset: 16,
                    bytes: 32,
                }],
                &[0u8; 32],
            )
            .unwrap_err(),
            AccelError::ModelInvalid("plan_const_bounds")
        );

        // 4. Bad BAR slots (< 3 and >= 32)
        for bad_slot in [0, 2, 32, 99] {
            let bad_slot_plan = format!(
                r#"{{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {{"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"}},
  "output": {{"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"}},
  "steps": [
    {{"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{{"name":"input_features","bar_slot":{bad_slot},"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}}],
     "outputs": [{{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}}]}}
  ]
}}"#
            );
            assert_eq!(
                parse_bundle_plan(bad_slot_plan.as_bytes(), &manifest).unwrap_err(),
                AccelError::ModelInvalid("plan_bar_slot")
            );
        }

        // 5. Unknown top-level field
        let unknown_field = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "rogue_field": 123,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "steps": []
}"#;
        assert_eq!(
            parse_bundle_plan(unknown_field.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_fields")
        );

        // 6. Subgraph not in manifest.encoder_subgraphs
        let unlisted_anec = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_999.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;
        assert_eq!(
            parse_bundle_plan(unlisted_anec.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_unknown_anec")
        );
    }

    #[test]
    fn real_schema_dag_execution_evicts_intermediates_and_uses_host_consts() {
        // Exercises the full ane_bundle_v1 schema shape (model_name, audio_sec,
        // stats, host_consts, sim_td_* step metadata, seq_packed + 4D nchw +
        // 3D nchw, multi-output fan-out and multi-input fan-in, and eviction).
        let base = std::env::temp_dir().join(format!(
            "rouge-dictation-plan-dag-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let models_root = base.join("models");
        let model_dir = models_root.join("nano-dag");
        let keys_dir = base.join("keys");
        fs::create_dir_all(&model_dir).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();

        let key = TestKey::new();
        fs::write(keys_dir.join("k.pub"), key.key_file()).unwrap();

        // Step 0: input_features [1, 4, 128] (seq_packed BAR 5)
        //      -> mid_seq [1, 2, 4] (seq_packed BAR 4) + mid_4d [1, 1, 2, 4] (nchw BAR 6)
        // Step 1: mid_4d [1, 1, 2, 4] (nchw BAR 5) + rope_cos [1, 1, 2, 4] (host_const BAR 6)
        //      -> attn_3d [1, 4, 2] (3D nchw BAR 4)
        // Step 2: mid_seq [1, 2, 4] (seq_packed BAR 5) + attn_3d [1, 4, 2] (3D nchw BAR 6)
        //      + rope_sin [1, 1, 2, 4] (host_const BAR 7)
        //      -> last_hidden_state [1, 2, 4] (seq_packed BAR 4)
        let sg0 = build_anec_for_surfaces(
            &[(5, [1, 128, 1, 4])],
            &[(4, [1, 4, 1, 2]), (6, [1, 1, 2, 4])],
        );
        let sg1 = build_anec_for_surfaces(
            &[(5, [1, 1, 2, 4]), (6, [1, 1, 2, 4])],
            &[(4, [1, 4, 1, 2])],
        );
        let sg2 = build_anec_for_surfaces(
            &[(5, [1, 4, 1, 2]), (6, [1, 4, 1, 2]), (7, [1, 1, 2, 4])],
            &[(4, [1, 4, 1, 2])],
        );

        let mut hc_bytes = Vec::new();
        // rope_cos: all 2.0f32 (8 floats = 32 bytes)
        for _ in 0..8 {
            hc_bytes.extend_from_slice(&2.0f32.to_le_bytes());
        }
        // rope_sin: all 0.5f32 (8 floats = 32 bytes)
        for _ in 0..8 {
            hc_bytes.extend_from_slice(&0.5f32.to_le_bytes());
        }

        let plan_json = r#"{
  "schema_version": "ane_bundle_v1",
  "model_name": "main_graph",
  "frames": 4,
  "audio_sec": 0.0400,
  "input": {"name": "input_features", "shape": [1, 4, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "stats": {"total_subgraphs": 3, "ane_subgraphs": 3, "host_subgraphs": 0, "ane_coverage_pct": 100.00},
  "host_consts": [
    {"name": "/layers.0/self_attn/Unsqueeze_6_output_0", "dtype": "f32", "shape": [1, 1, 2, 4], "offset": 0, "bytes": 32},
    {"name": "/layers.0/self_attn/Unsqueeze_7_output_0", "dtype": "f32", "shape": [1, 1, 2, 4], "offset": 32, "bytes": 32}
  ],
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec", "td_count": 1, "td_size": 16, "tsk_size": 32, "krn_size": 32, "sim_td_offset": 0, "sim_td_size": 32, "sim_td_first_words": 4, "ops_summary": "AneConv2dx1",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,4,128],"nchw":[1,128,1,4],"storage":"seq_packed"}],
     "outputs": [{"name":"mid_seq","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}, {"name":"mid_4d","bar_slot":6,"logical_shape":[1,1,2,4],"nchw":[1,1,2,4],"storage":"nchw"}]},
    {"kind": "ane", "id": 1, "anec": "sg_001.anec", "td_count": 1, "td_size": 16, "tsk_size": 32, "krn_size": 32, "sim_td_offset": 32, "sim_td_size": 32, "sim_td_first_words": 4, "ops_summary": "AneBinaryx1",
     "inputs": [{"name":"mid_4d","bar_slot":5,"logical_shape":[1,1,2,4],"nchw":[1,1,2,4],"storage":"nchw"}, {"name":"/layers.0/self_attn/Unsqueeze_6_output_0","bar_slot":6,"logical_shape":[1,1,2,4],"nchw":[1,1,2,4],"storage":"nchw"}],
     "outputs": [{"name":"attn_3d","bar_slot":4,"logical_shape":[1,4,2],"nchw":[1,4,1,2],"storage":"nchw"}]},
    {"kind": "ane", "id": 2, "anec": "sg_002.anec", "td_count": 1, "td_size": 16, "tsk_size": 32, "krn_size": 32, "sim_td_offset": 64, "sim_td_size": 32, "sim_td_first_words": 4, "ops_summary": "AneBinaryx2",
     "inputs": [{"name":"mid_seq","bar_slot":5,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}, {"name":"attn_3d","bar_slot":6,"logical_shape":[1,4,2],"nchw":[1,4,1,2],"storage":"nchw"}, {"name":"/layers.0/self_attn/Unsqueeze_7_output_0","bar_slot":7,"logical_shape":[1,1,2,4],"nchw":[1,1,2,4],"storage":"nchw"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;

        let files_to_write: &[(&str, &[u8])] = &[
            ("sg_000.anec", &sg0),
            ("sg_001.anec", &sg1),
            ("sg_002.anec", &sg2),
            ("plan.json", plan_json.as_bytes()),
            ("host_consts.bin", &hc_bytes),
            ("decoder.cad2", b"CAD2"),
            ("tokenizer.json", b"{}"),
        ];
        let mut entries = Vec::new();
        for &(name, data) in files_to_write {
            fs::write(model_dir.join(name), data).unwrap();
            entries.push(format!(
                r#"{{"path": "{name}", "sha256": "{}", "size": {}}}"#,
                sha256_hex(data).unwrap(),
                data.len()
            ));
        }

        let manifest_json = format!(
            r#"{{
  "format_version": 1,
  "model_id": "nano-dag",
  "accelerator": "apple-h13",
  "mel_frames": 4,
  "enc_frames": 2,
  "enc_dim": 4,
  "encoder_subgraphs": ["sg_000.anec", "sg_001.anec", "sg_002.anec"],
  "plan_json": "plan.json",
  "host_consts_bin": "host_consts.bin",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [{}]
}}"#,
            entries.join(", ")
        );
        fs::write(model_dir.join("manifest.json"), manifest_json.as_bytes()).unwrap();
        fs::write(
            model_dir.join("manifest.sig"),
            key.signature_file(b"rouge/model-manifest/v1", manifest_json.as_bytes()),
        )
        .unwrap();

        let keys = load_pinned_keys(&keys_dir);
        let dir_fd = open_model_dir(&models_root, "nano-dag").unwrap();
        let manifest = verify_manifest_in_dir(dir_fd.as_fd(), "nano-dag", &keys).unwrap();
        let plan_bytes = load_verified_file(dir_fd.as_fd(), &manifest, "plan.json").unwrap();
        let plan = parse_bundle_plan(&plan_bytes, &manifest).unwrap();
        let hc_raw = load_verified_file(dir_fd.as_fd(), &manifest, "host_consts.bin").unwrap();
        let host_consts = parse_host_consts(&plan.host_consts, &hc_raw).unwrap();

        // Build mel [1, 4, 128] where frame t, bin m has value (t + 1) as f32.
        let mut mel = vec![0.0f32; 4 * 128];
        for t in 0..4 {
            for m in 0..128 {
                mel[t * 128 + m] = (t + 1) as f32;
            }
        }

        let mut step_counter = 0usize;
        let mut live_snapshots: Vec<Vec<String>> = Vec::new();
        let result = execute_bundle_plan_with_observer(
            &plan,
            dir_fd.as_fd(),
            &manifest,
            &mel,
            host_consts,
            |_anec, inputs| {
                let cur = step_counter;
                step_counter += 1;
                let decode_f16s = |raw: &[u8]| -> Vec<f32> {
                    raw.chunks_exact(2)
                        .map(|c| f16_to_f32(u16::from_le_bytes([c[0], c[1]])))
                        .collect()
                };
                let encode_f16s = |vals: &[f32]| -> Vec<u8> {
                    let mut out = Vec::with_capacity(vals.len() * 2);
                    for &v in vals {
                        out.extend_from_slice(&f32_to_f16(v).to_le_bytes());
                    }
                    out
                };
                match cur {
                    0 => {
                        // Verify seq_packed mel [1, 128, 1, 4]: channel c, time t -> value (t+1).
                        let in5 = decode_f16s(inputs.iter().find(|(s, _)| *s == 5).unwrap().1);
                        assert_eq!(in5.len(), 512);
                        for c in 0..128 {
                            for t in 0..4 {
                                assert_eq!(in5[c * 4 + t], (t + 1) as f32);
                            }
                        }
                        // Output mid_seq [1, 4, 1, 2] = [1, 1, 2, 2, 3, 3, 4, 4] (c=0..4, t=0..2)
                        // -> logical [1, 2, 4] is [[1,2,3,4], [1,2,3,4]].
                        let mid_seq_nchw = vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0];
                        // Output mid_4d [1, 1, 2, 4] = [10, 20, 30, 40, 50, 60, 70, 80]
                        let mid_4d = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
                        Ok(vec![(4, encode_f16s(&mid_seq_nchw)), (6, encode_f16s(&mid_4d))])
                    }
                    1 => {
                        let m4 = decode_f16s(inputs.iter().find(|(s, _)| *s == 5).unwrap().1);
                        let rc = decode_f16s(inputs.iter().find(|(s, _)| *s == 6).unwrap().1);
                        assert_eq!(rc, vec![2.0; 8]);
                        // Elementwise multiply mid_4d * rope_cos -> attn_3d [1, 4, 1, 2]
                        let prod: Vec<f32> = m4.iter().zip(rc.iter()).map(|(a, b)| a * b).collect();
                        Ok(vec![(4, encode_f16s(&prod))])
                    }
                    2 => {
                        let ms = decode_f16s(inputs.iter().find(|(s, _)| *s == 5).unwrap().1);
                        let a3 = decode_f16s(inputs.iter().find(|(s, _)| *s == 6).unwrap().1);
                        let rs = decode_f16s(inputs.iter().find(|(s, _)| *s == 7).unwrap().1);
                        assert_eq!(rs, vec![0.5; 8]);
                        // Combine in NCHW [1, 4, 1, 2]: ms + a3 * rs
                        let out_nchw: Vec<f32> = ms
                            .iter()
                            .zip(a3.iter())
                            .zip(rs.iter())
                            .map(|((m, a), r)| m + a * r)
                            .collect();
                        Ok(vec![(4, encode_f16s(&out_nchw))])
                    }
                    _ => unreachable!(),
                }
            },
            |_step_idx, live| {
                let mut names: Vec<String> = live.keys().cloned().collect();
                names.sort();
                live_snapshots.push(names);
            },
        )
        .unwrap();

        // Verify immediate eviction at every step!
        assert_eq!(
            live_snapshots,
            vec![
                // After step 0: input_features evicted; mid_4d and mid_seq live
                vec!["mid_4d".to_string(), "mid_seq".to_string()],
                // After step 1: mid_4d evicted; attn_3d and mid_seq live
                vec!["attn_3d".to_string(), "mid_seq".to_string()],
                // After step 2: mid_seq & attn_3d evicted; only last_hidden_state remains
                vec!["last_hidden_state".to_string()],
            ]
        );

        // Expected NCHW [1, 4, 1, 2] out_nchw:
        // ms = [1, 1, 2, 2, 3, 3, 4, 4]
        // a3 = [20, 40, 60, 80, 100, 120, 140, 160]
        // a3 * 0.5 = [10, 20, 30, 40, 50, 60, 70, 80]
        // out_nchw = [11, 21, 32, 42, 53, 63, 74, 84] (indexed as c*2 + t)
        // Unpacked seq_packed [1, 2, 4] (indexed as t*4 + c):
        // t=0: [11, 32, 53, 74], t=1: [21, 42, 63, 84]
        assert_eq!(result, vec![11.0, 32.0, 53.0, 74.0, 21.0, 42.0, 63.0, 84.0]);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn validate_step_anec_header_rejects_mismatched_bars_and_shapes() {
        let step = AneStep {
            id: 0,
            anec: "sg_000.anec".into(),
            inputs: vec![SurfaceSpec {
                name: "in0".into(),
                bar_slot: 5,
                logical_shape: vec![1, 4, 128],
                nchw: [1, 128, 1, 4],
                elems: 512,
                storage: StorageKind::SeqPacked,
            }],
            outputs: vec![SurfaceSpec {
                name: "out0".into(),
                bar_slot: 4,
                logical_shape: vec![1, 2, 4],
                nchw: [1, 4, 1, 2],
                elems: 8,
                storage: StorageKind::SeqPacked,
            }],
        };

        // Matching header succeeds.
        let good = build_anec_for_surfaces(&[(5, [1, 128, 1, 4])], &[(4, [1, 4, 1, 2])]);
        validate_step_anec_header(&step, &parse_anec_header(&good).unwrap()).unwrap();

        // Wrong BAR slot (input on slot 6 instead of 5) fails.
        let wrong_slot = build_anec_for_surfaces(&[(6, [1, 128, 1, 4])], &[(4, [1, 4, 1, 2])]);
        assert_eq!(
            validate_step_anec_header(&step, &parse_anec_header(&wrong_slot).unwrap()).unwrap_err(),
            AccelError::ModelInvalid("anec_bar_mismatch")
        );

        // Wrong NCHW shape on input slot fails.
        let wrong_shape = build_anec_for_surfaces(&[(5, [1, 64, 1, 8])], &[(4, [1, 4, 1, 2])]);
        assert_eq!(
            validate_step_anec_header(&step, &parse_anec_header(&wrong_shape).unwrap()).unwrap_err(),
            AccelError::ModelInvalid("anec_input_shape")
        );

        // Extra output slot in .anec fails.
        let extra_out = build_anec_for_surfaces(
            &[(5, [1, 128, 1, 4])],
            &[(4, [1, 4, 1, 2]), (6, [1, 4, 1, 2])],
        );
        assert_eq!(
            validate_step_anec_header(&step, &parse_anec_header(&extra_out).unwrap()).unwrap_err(),
            AccelError::ModelInvalid("anec_io_count")
        );
    }

    #[test]
    fn live_tensor_budget_skips_unused_and_evicts_before_run_step() {
        let base = std::env::temp_dir().join(format!(
            "rouge-dictation-plan-budget-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let models_root = base.join("models");
        let model_dir = models_root.join("budget-test");
        let keys_dir = base.join("keys");
        fs::create_dir_all(&model_dir).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();

        let key = TestKey::new();
        fs::write(keys_dir.join("k.pub"), key.key_file()).unwrap();

        // Single step: mel [1, 4, 128] (512 f32 = 2048 B) -> out [1, 2, 256] (512 f32 = 2048 B)
        let sg0 = build_anec_for_surfaces(&[(5, [1, 128, 1, 4])], &[(4, [1, 256, 1, 2])]);
        let plan_json = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 4,
  "input": {"name": "input_features", "shape": [1, 4, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 256], "dtype": "f32"},
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,4,128],"nchw":[1,128,1,4],"storage":"seq_packed"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,256],"nchw":[1,256,1,2],"storage":"seq_packed"}]}
  ]
}"#;
        let files_to_write: &[(&str, &[u8])] = &[
            ("sg_000.anec", &sg0),
            ("plan.json", plan_json.as_bytes()),
            ("decoder.cad2", b"CAD2"),
            ("tokenizer.json", b"{}"),
        ];
        let mut entries = Vec::new();
        for &(name, data) in files_to_write {
            fs::write(model_dir.join(name), data).unwrap();
            entries.push(format!(
                r#"{{"path": "{name}", "sha256": "{}", "size": {}}}"#,
                sha256_hex(data).unwrap(),
                data.len()
            ));
        }
        let manifest_json = format!(
            r#"{{
  "format_version": 1,
  "model_id": "budget-test",
  "accelerator": "apple-h13",
  "mel_frames": 4,
  "enc_frames": 2,
  "enc_dim": 256,
  "encoder_subgraphs": ["sg_000.anec"],
  "plan_json": "plan.json",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [{}]
}}"#,
            entries.join(", ")
        );
        fs::write(model_dir.join("manifest.json"), manifest_json.as_bytes()).unwrap();
        fs::write(
            model_dir.join("manifest.sig"),
            key.signature_file(b"rouge/model-manifest/v1", manifest_json.as_bytes()),
        )
        .unwrap();

        let keys = load_pinned_keys(&keys_dir);
        let dir_fd = open_model_dir(&models_root, "budget-test").unwrap();
        let manifest = verify_manifest_in_dir(dir_fd.as_fd(), "budget-test", &keys).unwrap();
        let plan_bytes = load_verified_file(dir_fd.as_fd(), &manifest, "plan.json").unwrap();
        let plan = parse_bundle_plan(&plan_bytes, &manifest).unwrap();

        let mel = vec![1.0f32; 4 * 128]; // 2048 B
        let out_fp16 = vec![0u8; 2 * 256 * 2];

        // Unused host_const larger than the budget must be skipped rather than failing.
        let mut hc_unused = HashMap::new();
        hc_unused.insert("unused_const".to_string(), vec![0.0f32; 4096]);

        // With budget == 2048 B (exact size of input OR output, NOT input + output),
        // execution succeeds ONLY because input is evicted BEFORE run_step / output insertion.
        let ok = execute_bundle_plan_with_budget_and_observer(
            &plan,
            dir_fd.as_fd(),
            &manifest,
            &mel,
            hc_unused,
            2048,
            |_anec, _inputs| Ok(vec![(4, out_fp16.clone())]),
            |_, _| {},
        );
        assert!(ok.is_ok(), "eviction before run_step must keep peak live bytes <= 2048: {ok:?}");

        // With budget == 2044 B (< 2048 B), execution must fail closed with plan_live_budget.
        let err = execute_bundle_plan_with_budget_and_observer(
            &plan,
            dir_fd.as_fd(),
            &manifest,
            &mel,
            HashMap::new(),
            2044,
            |_anec, _inputs| Ok(vec![(4, out_fp16.clone())]),
            |_, _| {},
        )
        .unwrap_err();
        assert_eq!(err, AccelError::ModelInvalid("plan_live_budget"));

        // Direct parse_host_consts must also reject overlapping ranges.
        assert_eq!(
            parse_host_consts(
                &[
                    HostConstSpec {
                        name: "a".into(),
                        shape: vec![4],
                        offset: 0,
                        bytes: 16,
                    },
                    HostConstSpec {
                        name: "b".into(),
                        shape: vec![4],
                        offset: 8,
                        bytes: 16,
                    },
                ],
                &[0u8; 32],
            )
            .unwrap_err(),
            AccelError::ModelInvalid("plan_const_overlap")
        );

        let _ = fs::remove_dir_all(&base);
    }
}
