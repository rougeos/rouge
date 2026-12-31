// SPDX-License-Identifier: GPL-3.0-only
//! Apple Neural Engine (`apple-ane-v1`) accelerator backend implementing
//! [`crate::accel::AccelBackend`].

pub mod anec;
pub mod plan;
pub mod uapi;

use crate::accel::{AccelBackend, AccelError, AccelProfile, MAX_PROFILE_BO_BYTES};
use crate::math::{f16_to_f32, f32_to_f16};
use crate::mel::N_MELS;
use crate::models::{load_verified_file, ModelError, ModelManifest};
use anec::parse_anec_header;
use plan::{execute_bundle_plan, parse_bundle_plan, parse_host_consts};
use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use uapi::{accelerator_matches_chip_family, linux_client::AneDevice, AneError};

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
    ) -> Result<Vec<f32>, AccelError> {
        if manifest.encoder_subgraphs.is_empty() {
            return Err(AccelError::ModelInvalid("no_encoder_subgraphs"));
        }
        let expected_mel_elems = mel_frames
            .checked_mul(N_MELS)
            .ok_or(AccelError::ModelInvalid("mel_shape_overflow"))?;
        if mel_data.len() != expected_mel_elems {
            return Err(AccelError::Failed("mel_shape_mismatch"));
        }

        let dev = self.open_device().map_err(|e| match e {
            AneError::Unavailable(c) => AccelError::Unavailable(c),
            AneError::Failed(_) => AccelError::Failed("accel_open"),
        })?;
        if !accelerator_matches_chip_family(&manifest.accelerator, dev.caps.chip_family) {
            return Err(AccelError::Unavailable("accelerator_mismatch"));
        }

        if let Some(plan_path) = manifest.plan_json.as_deref() {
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
                let hc_bytes =
                    load_verified_file(model_dir_fd, manifest, hc_path).map_err(|e| match e {
                        ModelError::NotFound => AccelError::ModelInvalid("not_found"),
                        ModelError::Invalid(c) => AccelError::ModelInvalid(c),
                    })?;
                let parsed = parse_host_consts(&plan.host_consts, &hc_bytes)?;
                drop(hc_bytes);
                parsed
            };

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
            return Ok(hidden);
        }

        let mut current_tensor = Vec::with_capacity(mel_data.len() * 2);
        for &v in mel_data {
            current_tensor.extend_from_slice(&f32_to_f16(v).to_le_bytes());
        }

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

            let (_, raw_out) = outputs
                .into_iter()
                .next()
                .ok_or(AccelError::Failed("accel_no_output"))?;
            let out_layout = hdr
                .surface_layout(out_slots[0])
                .map_err(|_| AccelError::ModelInvalid("anec_invalid"))?;
            if raw_out.len() != out_layout.logical_bytes {
                return Err(AccelError::Failed("accel_output_shape"));
            }
            current_tensor = raw_out;
        }

        // Release device descriptor before converting output and loading decoder weights.
        drop(dev);

        if current_tensor.is_empty() || current_tensor.len() % 2 != 0 {
            return Err(AccelError::Failed("accel_output_shape"));
        }
        let total_elems = current_tensor.len() / 2;
        let mut hidden = Vec::with_capacity(total_elems);
        for pair in current_tensor.chunks_exact(2) {
            hidden.push(f16_to_f32(u16::from_le_bytes([pair[0], pair[1]])));
        }
        Ok(hidden)
    }
}
