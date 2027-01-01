// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-audio-dsp` CLI & Stage 1 Signal-Path Speaker Protection Service Entrypoint (`T600`).

use std::path::PathBuf;
use std::process::ExitCode;

use rouge_audio_dsp::log;
use rouge_audio_dsp::profiles::{load_profiles, match_profile, read_system_machine_ids};
#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
use rouge_audio_dsp::thermal_sense::DEFAULT_STATE_DIR;

/// Disable core dumps, ptrace attachment, and `/proc/pid/mem` inspection unconditionally
/// on Linux (`PR_SET_DUMPABLE = 0`) so raw IV-sense samples can never leak to crash handlers
/// or unprivileged tracers (speaker-as-microphone privacy hardening).
#[cfg(target_os = "linux")]
fn disable_dumpable() -> Result<(), String> {
    use std::ffi::{c_int, c_ulong};
    const PR_SET_DUMPABLE: c_int = 4;
    extern "C" {
        fn prctl(option: c_int, arg2: c_ulong, arg3: c_ulong, arg4: c_ulong, arg5: c_ulong) -> c_int;
    }
    // SAFETY: `prctl(PR_SET_DUMPABLE, 0, 0, 0, 0)` takes five plain integer arguments.
    if unsafe { prctl(PR_SET_DUMPABLE, 0, 0, 0, 0) } < 0 {
        return Err(format!(
            "prctl(PR_SET_DUMPABLE, 0) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Run,
    CheckProfile,
    Check,
    Help,
}

fn parse_args() -> Result<(Mode, Option<PathBuf>, Option<PathBuf>), String> {
    let (mut mode, mut dir, mut state_dir) = (Mode::Run, None, None);
    let mut args = std::env::args_os().skip(1);
    while let Some(raw) = args.next() {
        match raw.to_str().ok_or("invalid non-UTF-8 argument")? {
            "-h" | "--help" => return Ok((Mode::Help, None, None)),
            "--check-profile" => mode = Mode::CheckProfile,
            "--check" => mode = Mode::Check,
            "--profiles-dir" => {
                let p = args.next().ok_or("--profiles-dir requires a path")?;
                let s = p
                    .to_str()
                    .ok_or("invalid non-UTF-8 path for --profiles-dir")?;
                if s.is_empty() {
                    return Err("--profiles-dir path must not be empty".into());
                }
                dir = Some(PathBuf::from(s));
            }
            "--state-dir" => {
                let p = args.next().ok_or("--state-dir requires a path")?;
                let s = p
                    .to_str()
                    .ok_or("invalid non-UTF-8 path for --state-dir")?;
                if s.is_empty() {
                    return Err("--state-dir path must not be empty".into());
                }
                state_dir = Some(PathBuf::from(s));
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    Ok((mode, dir, state_dir))
}

fn main() -> ExitCode {
    #[cfg(target_os = "linux")]
    if let Err(e) = disable_dumpable() {
        log!("rouge-audio-dsp: {e}");
        return ExitCode::FAILURE;
    }

    let (mode, profiles_dir, state_dir) = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            log!("rouge-audio-dsp: {e}");
            return ExitCode::from(2);
        }
    };
    if mode == Mode::Help {
        _ = std::io::Write::write_all(
            &mut std::io::stdout(),
            b"Usage: rouge-audio-dsp [--profiles-dir PATH] [--state-dir PATH] [--check-profile | --check] [-h|--help]\n",
        );
        return ExitCode::SUCCESS;
    }
    let profiles = match load_profiles(profiles_dir.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            log!("rouge-audio-dsp: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Exit 0 ONLY when machine identity was read cleanly and no profile matches (Run/CheckProfile).
    let machine_ids = match read_system_machine_ids() {
        Ok(ids) => ids,
        Err(e) => {
            log!("rouge-audio-dsp: {e}");
            return ExitCode::FAILURE;
        }
    };
    let matched = match match_profile(&profiles, &machine_ids) {
        Ok(m) => m,
        Err(e) => {
            log!("rouge-audio-dsp: {e}");
            return ExitCode::FAILURE;
        }
    };
    if mode == Mode::CheckProfile {
        match matched {
            Some(p) => _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("matched={} guard={}\n", p.id, p.kernel_guard.kind)),
            None => _ = std::io::Write::write_all(&mut std::io::stdout(), b"none\n"),
        }
        return ExitCode::SUCCESS;
    }
    let Some(profile) = matched else {
        if mode == Mode::Check {
            log!(
                "rouge-audio-dsp: check failed: no matching speaker protection profile for this machine"
            );
            return ExitCode::FAILURE;
        }
        log!(
            "rouge-audio-dsp: no matching speaker protection profile for this machine; exiting"
        );
        return ExitCode::SUCCESS;
    };

    #[cfg(all(
        target_os = "linux",
        target_env = "gnu",
        target_endian = "little",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    {
        let eff_state_dir = state_dir.unwrap_or_else(|| PathBuf::from(DEFAULT_STATE_DIR));
        match mode {
            Mode::Check => {
                match rouge_audio_dsp::pcm_linux::run_alsa_signal_path_check_with_state_dir(
                    profile,
                    &eff_state_dir,
                ) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        log!("rouge-audio-dsp: {e}");
                        ExitCode::FAILURE
                    }
                }
            }
            Mode::Run => {
                match rouge_audio_dsp::pcm_linux::run_alsa_signal_path_lease_service_with_state_dir(
                    profile,
                    &eff_state_dir,
                ) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        log!("rouge-audio-dsp: {}", e.message);
                        ExitCode::from(e.exit_code)
                    }
                }
            }
            Mode::CheckProfile | Mode::Help => unreachable!(),
        }
    }
    #[cfg(not(all(
        target_os = "linux",
        target_env = "gnu",
        target_endian = "little",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    {
        let _ = state_dir;
        log!(
            "rouge-audio-dsp: profile {} requires Linux x86_64/aarch64 glibc backend",
            profile.id
        );
        ExitCode::FAILURE
    }
}
