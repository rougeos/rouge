// SPDX-License-Identifier: GPL-3.0-only
//! Apple Neural Engine (`apple-ane-v1`) accelerator backend implementing
//! [`crate::accel::AccelBackend`].

pub mod anec;
pub mod plan;
pub mod uapi;

use crate::accel::{AccelBackend, AccelError, AccelProfile, EncoderOutput, MAX_PROFILE_BO_BYTES};
use crate::math::{f16_to_f32, f32_to_f16};
use crate::mel::N_MELS;
use crate::models::{load_verified_file, ModelError, ModelManifest};
use anec::{parse_anec_header, AnecSurfaceLayout};
use plan::{
    execute_bundle_plan, parse_bundle_plan, parse_host_consts, MAX_HOST_CONSTS_BYTES,
    MAX_PLAN_JSON_BYTES,
};
use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use uapi::{accelerator_matches_chip_family, linux_client::AneDevice, AneError};

pub(crate) fn derive_legacy_output_shape(
    layout: &AnecSurfaceLayout,
    manifest: &ModelManifest,
) -> Result<(usize, usize), AccelError> {
    if layout.n != 1 {
        return Err(AccelError::Failed("accel_output_shape"));
    }
    let (frames, dim) = match (layout.c, layout.h, layout.w) {
        (1, h, w) => (h, w),
        (c, 1, w) => (c, w),
        (c, h, 1) => (c, h),
        _ => return Err(AccelError::Failed("accel_output_shape")),
    };
    if frames == 0 || dim == 0 || frames.checked_mul(dim) != Some(layout.logical_elems) {
        return Err(AccelError::Failed("accel_output_shape"));
    }
    if let Some(ef) = manifest.enc_frames {
        if frames != ef {
            return Err(AccelError::Failed("accel_output_shape"));
        }
    }
    if let Some(ed) = manifest.enc_dim {
        if dim != ed {
            return Err(AccelError::Failed("accel_output_shape"));
        }
    }
    Ok((frames, dim))
}

#[derive(Debug, Clone)]
pub struct AppleAneBackend {
    device: String,
    fallback_device: Option<String>,
    drm_driver_name: String,
    max_total_bo_bytes: usize,
}

impl AppleAneBackend {
    pub fn from_profile(profile: AccelProfile) -> Self {
        Self {
            device: profile.device,
            fallback_device: profile.fallback_device,
            drm_driver_name: profile.drm_driver_name,
            max_total_bo_bytes: profile.max_total_bo_bytes.min(MAX_PROFILE_BO_BYTES),
        }
    }

    /// Construct a backend targeting an explicit device node (used by tests
    /// and standalone `--worker --accel-device <path>` benchmarking).
    pub fn from_device_override(device: &str) -> Self {
        Self {
            device: device.to_string(),
            fallback_device: None,
            drm_driver_name: "ane".to_string(),
            max_total_bo_bytes: MAX_PROFILE_BO_BYTES,
        }
    }

    fn open_device(&self) -> Result<AneDevice, AneError> {
        AneDevice::open_with_config(
            &self.device,
            self.fallback_device.as_deref(),
            &self.drm_driver_name,
            self.max_total_bo_bytes,
        )
    }
}

impl AccelBackend for AppleAneBackend {
    fn probe(&self) -> (bool, Option<String>) {
        match self.open_device() {
            Ok(dev) => (true, Some(dev.accelerator_name().to_string())),
            Err(_) => (false, None),
        }
    }

    fn matches_accelerator(&self, model_accel: &str) -> bool {
        match self.open_device() {
            Ok(dev) => accelerator_matches_chip_family(model_accel, dev.caps.chip_family),
            Err(_) => false,
        }
    }

    fn run_encoder(
        &self,
        model_dir_fd: BorrowedFd<'_>,
        manifest: &ModelManifest,
        mel_data: &[f32],
        mel_frames: usize,
    ) -> Result<EncoderOutput, AccelError> {
        if manifest.encoder_subgraphs.is_empty() {
            return Err(AccelError::ModelInvalid("no_encoder_subgraphs"));
        }
        let expected_mel_elems = mel_frames
            .checked_mul(N_MELS)
            .ok_or(AccelError::ModelInvalid("mel_shape_overflow"))?;
        if mel_data.len() != expected_mel_elems {
            return Err(AccelError::Failed("mel_shape_mismatch"));
        }

        if let Some(plan_path) = manifest.plan_json.as_deref() {
            let plan_entry = manifest
                .file_entry(plan_path)
                .ok_or(AccelError::ModelInvalid("missing_required_file"))?;
            if plan_entry.size == 0 || plan_entry.size > MAX_PLAN_JSON_BYTES as u64 {
                return Err(AccelError::ModelInvalid("plan_size"));
            }
            let plan_bytes =
                load_verified_file(model_dir_fd, manifest, plan_path).map_err(|e| match e {
                    ModelError::NotFound => AccelError::ModelInvalid("not_found"),
                    ModelError::Invalid(c) => AccelError::ModelInvalid(c),
                })?;
            let plan = parse_bundle_plan(&plan_bytes, manifest)?;
            drop(plan_bytes);

            let host_consts = if plan.host_consts.is_empty() {
                HashMap::new()
            } else {
                let hc_path = manifest
                    .host_consts_bin
                    .as_deref()
                    .ok_or(AccelError::ModelInvalid("missing_host_consts"))?;
                let hc_entry = manifest
                    .file_entry(hc_path)
                    .ok_or(AccelError::ModelInvalid("missing_required_file"))?;
                if hc_entry.size > MAX_HOST_CONSTS_BYTES as u64 {
                    return Err(AccelError::ModelInvalid("plan_const_bounds"));
                }
                let hc_bytes =
                    load_verified_file(model_dir_fd, manifest, hc_path).map_err(|e| match e {
                        ModelError::NotFound => AccelError::ModelInvalid("not_found"),
                        ModelError::Invalid(c) => AccelError::ModelInvalid(c),
                    })?;
                let parsed = parse_host_consts(&plan.host_consts, &hc_bytes)?;
                drop(hc_bytes);
                parsed
            };

            let (frames, dim) = plan.output_frames_dim()?;

            // Defer opening the accelerator device until plan.json and host_consts.bin
            // have passed all verification and schema checks.
            let dev = self.open_device().map_err(|e| match e {
                AneError::Unavailable(c) => AccelError::Unavailable(c),
                AneError::Failed(_) => AccelError::Failed("accel_open"),
            })?;
            if !accelerator_matches_chip_family(&manifest.accelerator, dev.caps.chip_family) {
                return Err(AccelError::Unavailable("accelerator_mismatch"));
            }

            let hidden = execute_bundle_plan(
                &plan,
                model_dir_fd,
                manifest,
                mel_data,
                host_consts,
                |anec_bytes, in_refs| {
                    dev.run_anec(anec_bytes, in_refs).map_err(|e| match e {
                        AneError::Unavailable(c) => AccelError::Unavailable(c),
                        AneError::Failed(_) => AccelError::Failed("accel_submit"),
                    })
                },
            )?;
            // Release device descriptor before loading decoder weights.
            drop(dev);
            if frames.checked_mul(dim) != Some(hidden.len()) {
                return Err(AccelError::Failed("accel_output_shape"));
            }
            return Ok(EncoderOutput {
                data: hidden,
                frames,
                dim,
            });
        }

        let dev = self.open_device().map_err(|e| match e {
            AneError::Unavailable(c) => AccelError::Unavailable(c),
            AneError::Failed(_) => AccelError::Failed("accel_open"),
        })?;
        if !accelerator_matches_chip_family(&manifest.accelerator, dev.caps.chip_family) {
            return Err(AccelError::Unavailable("accelerator_mismatch"));
        }

        let mut current_tensor = Vec::with_capacity(mel_data.len() * 2);
        for &v in mel_data {
            current_tensor.extend_from_slice(&f32_to_f16(v).to_le_bytes());
        }

        let mut last_out_layout: Option<AnecSurfaceLayout> = None;
        for (idx, sg_path) in manifest.encoder_subgraphs.iter().enumerate() {
            let anec_bytes =
                load_verified_file(model_dir_fd, manifest, sg_path).map_err(|e| match e {
                    ModelError::NotFound => AccelError::ModelInvalid("not_found"),
                    ModelError::Invalid(c) => AccelError::ModelInvalid(c),
                })?;
            let hdr =
                parse_anec_header(&anec_bytes).map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
            let in_slots = hdr.input_slots();
            let out_slots = hdr.output_slots();
            if in_slots.len() != 1 || out_slots.len() != 1 {
                return Err(AccelError::ModelInvalid("anec_io_count"));
            }
            let in_slot = in_slots[0];
            let in_layout = hdr
                .surface_layout(in_slot)
                .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
            if idx == 0 && in_layout.logical_elems != expected_mel_elems {
                return Err(AccelError::ModelInvalid("anec_input_shape"));
            }
            if current_tensor.len() != in_layout.logical_bytes {
                return Err(AccelError::ModelInvalid("anec_input_shape"));
            }

            let outputs = dev
                .run_anec(&anec_bytes, &[(in_slot, &current_tensor)])
                .map_err(|e| match e {
                    AneError::Unavailable(c) => AccelError::Unavailable(c),
                    AneError::Failed(_) => AccelError::Failed("accel_submit"),
                })?;
            // Immediately drop raw subgraph bytes before advancing to the next stage.
            drop(anec_bytes);

            if outputs.len() != 1 {
                return Err(AccelError::Failed("accel_output_count"));
            }
            let (out_slot, raw_out) = outputs
                .into_iter()
                .next()
                .ok_or(AccelError::Failed("accel_no_output"))?;
            if out_slot != out_slots[0] {
                return Err(AccelError::Failed("accel_output_slot"));
            }
            let out_layout = hdr
                .surface_layout(out_slots[0])
                .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
            if raw_out.len() != out_layout.logical_bytes {
                return Err(AccelError::Failed("accel_output_shape"));
            }
            last_out_layout = Some(out_layout);
            current_tensor = raw_out;
        }

        // Release device descriptor before converting output and loading decoder weights.
        drop(dev);

        let out_layout = last_out_layout.ok_or(AccelError::Failed("accel_no_output"))?;
        if current_tensor.is_empty()
            || current_tensor.len() % 2 != 0
            || current_tensor.len() != out_layout.logical_bytes
        {
            return Err(AccelError::Failed("accel_output_shape"));
        }
        let total_elems = current_tensor.len() / 2;
        let (frames, dim) = derive_legacy_output_shape(&out_layout, manifest)?;
        if frames.checked_mul(dim) != Some(total_elems) {
            return Err(AccelError::Failed("accel_output_shape"));
        }
        let mut hidden = Vec::with_capacity(total_elems);
        for pair in current_tensor.chunks_exact(2) {
            hidden.push(f16_to_f32(u16::from_le_bytes([pair[0], pair[1]])));
        }
        Ok(EncoderOutput {
            data: hidden,
            frames,
            dim,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ManifestFileEntry;
    use std::fs::{self, File};
    use std::os::fd::AsFd;

    fn test_manifest(plan_size: u64, hc_size: u64) -> ModelManifest {
        ModelManifest {
            format_version: 1,
            model_id: "m1".into(),
            accelerator: "apple-h13".into(),
            mel_frames: 4,
            enc_frames: Some(2),
            enc_dim: Some(4),
            eos_token_id: Some(3),
            supported_languages: None,
            encoder_subgraphs: vec!["sg_000.anec".into()],
            plan_json: Some("plan.json".into()),
            host_consts_bin: Some("host_consts.bin".into()),
            decoder_cad2: "decoder.cad2".into(),
            tokenizer_json: "tokenizer.json".into(),
            files: vec![
                ManifestFileEntry {
                    path: "sg_000.anec".into(),
                    sha256: [0u8; 32],
                    size: 4160,
                    fsverity: None,
                },
                ManifestFileEntry {
                    path: "plan.json".into(),
                    sha256: [0u8; 32],
                    size: plan_size,
                    fsverity: None,
                },
                ManifestFileEntry {
                    path: "host_consts.bin".into(),
                    sha256: [0u8; 32],
                    size: hc_size,
                    fsverity: None,
                },
            ],
        }
    }

    #[test]
    fn run_encoder_checks_plan_size_before_opening_device() {
        let dir = std::env::temp_dir().join(format!(
            "rouge-dictation-ane-defer-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let dir_file = File::open(&dir).unwrap();

        let backend = AppleAneBackend::from_device_override("/nonexistent/accel0");
        let mel = vec![0.0f32; 4 * N_MELS];

        // Oversized plan.json in manifest must be rejected with ModelInvalid("plan_size")
        // BEFORE reading the file or opening the accel device.
        let oversized = test_manifest((MAX_PLAN_JSON_BYTES as u64) + 1, 16);
        assert_eq!(
            backend
                .run_encoder(dir_file.as_fd(), &oversized, &mel, 4)
                .unwrap_err(),
            AccelError::ModelInvalid("plan_size")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn derive_legacy_output_shape_validates_dims_and_rejects_transpose() {
        let m = test_manifest(128, 16);
        let mk = |n, c, h, w| AnecSurfaceLayout {
            slot: 5,
            n,
            c,
            h,
            w,
            row_stride_bytes: w * 2,
            plane_stride_bytes: h * w * 2,
            logical_elems: n * c * h * w,
            logical_bytes: n * c * h * w * 2,
            required_bo_bytes: n * c * h * w * 2,
            tile_bytes: 16384,
        };
        assert_eq!(derive_legacy_output_shape(&mk(1, 1, 2, 4), &m), Ok((2, 4)));
        assert_eq!(derive_legacy_output_shape(&mk(1, 2, 1, 4), &m), Ok((2, 4)));
        assert_eq!(derive_legacy_output_shape(&mk(1, 2, 4, 1), &m), Ok((2, 4)));
        // Transposed [1, 1, 4, 2] must fail against enc_frames=2, enc_dim=4.
        assert_eq!(
            derive_legacy_output_shape(&mk(1, 1, 4, 2), &m),
            Err(AccelError::Failed("accel_output_shape"))
        );
        // Batch > 1 or non-singleton 3D must fail.
        assert_eq!(
            derive_legacy_output_shape(&mk(2, 1, 2, 4), &m),
            Err(AccelError::Failed("accel_output_shape"))
        );
        assert_eq!(
            derive_legacy_output_shape(&mk(1, 2, 2, 2), &m),
            Err(AccelError::Failed("accel_output_shape"))
        );
    }
}
