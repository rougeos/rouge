// SPDX-License-Identifier: MIT
//! `rouge-audio-dsp` CLI & Speaker Protection Service Entrypoint.

use std::path::PathBuf;
use std::process::ExitCode;

use rouge_audio_dsp::profiles::{load_profiles, match_profile, read_system_machine_ids};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Run,
    CheckProfile,
    Help,
}

struct CliArgs {
    mode: Mode,
    profiles_dir: Option<PathBuf>,
}

fn print_usage() {
    println!(
        "\
rouge-audio-dsp — Hardware-agnostic speaker thermal and excursion protection service

Usage:
  rouge-audio-dsp [OPTIONS]

Options:
  --profiles-dir PATH    Override default profile search directories with PATH
  --check-profile        Validate profiles, check machine match, and exit without opening /dev/snd
  -h, --help             Show this help"
    );
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = std::env::args_os().skip(1);
    let mut cli = CliArgs {
        mode: Mode::Run,
        profiles_dir: None,
    };

    while let Some(raw) = args.next() {
        let arg = raw
            .to_str()
            .ok_or_else(|| "invalid non-UTF-8 argument".to_string())?;
        match arg {
            "-h" | "--help" => {
                cli.mode = Mode::Help;
                return Ok(cli);
            }
            "--check-profile" => {
                cli.mode = Mode::CheckProfile;
            }
            "--profiles-dir" => {
                let raw_path = args
                    .next()
                    .ok_or_else(|| "--profiles-dir requires a path".to_string())?;
                let path_str = raw_path
                    .to_str()
                    .ok_or_else(|| "invalid non-UTF-8 path for --profiles-dir".to_string())?;
                if path_str.is_empty() {
                    return Err("--profiles-dir path must not be empty".to_string());
                }
                cli.profiles_dir = Some(PathBuf::from(path_str));
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    Ok(cli)
}

fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("rouge-audio-dsp: {e}");
            return ExitCode::from(2);
        }
    };

    if cli.mode == Mode::Help {
        print_usage();
        return ExitCode::SUCCESS;
    }

    let profiles = match load_profiles(cli.profiles_dir.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rouge-audio-dsp: {e}");
            return ExitCode::FAILURE;
        }
    };

    let machine_ids = read_system_machine_ids();
    let matched = match_profile(&profiles, &machine_ids);

    if cli.mode == Mode::CheckProfile {
        match matched {
            Some(p) => println!("matched={} guard={}", p.id, p.kernel_guard.kind_str()),
            None => println!("none"),
        }
        return ExitCode::SUCCESS;
    }

    let Some(profile) = matched else {
        eprintln!(
            "rouge-audio-dsp: no matching speaker protection profile for this machine; exiting"
        );
        return ExitCode::SUCCESS;
    };

    #[cfg(target_os = "linux")]
    {
        match rouge_audio_dsp::alsa::linux::run_alsa_volume_lock_service(profile) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("rouge-audio-dsp: {e}");
                ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!(
            "rouge-audio-dsp: profile {} requires Linux ALSA ioctl backend",
            profile.id
        );
        ExitCode::FAILURE
    }
}
