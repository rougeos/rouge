// SPDX-License-Identifier: MIT
//! `/usr/libexec/rouge/variants/apple/machine-secret` (`rouge-machine-secret-apple`)
//!
//! Hardware-backed `machine-secret` keeper for Apple Silicon Macs (`apple-sep`),
//! implementing the `machine-secret` CLI contract (`os/docs/sealing.md` section 5):
//!
//! - `probe [--wait SECONDS]` -> exit 0 (ready), 1 (absent), 2 (present but broken/timed out)
//! - `derive LABEL`           -> writes exact 32 raw non-zero secret bytes to stdout
//! - `describe`               -> prints canonical `key=value` backend description
//! - `clear`                  -> rotates hardware identity keybag secret + machine key via `SEP_KEY_CLEAR`

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use rouge_sep::machine_secret::{
    clear, derive_label, describe, probe, resolve_keeper_state_dir, DEFAULT_PROBE_WAIT_SECS,
    ENV_KEEPER_STATE,
};
#[cfg(feature = "mock")]
use rouge_sep::transport::MockSepTransport;
use rouge_sep::transport::{LinuxSepTransport, SepTransport};

fn usage() {
    #[cfg(feature = "mock")]
    eprintln!(
        "\
machine-secret (apple-sep backend)

USAGE:
  machine-secret [--mock] probe [--wait SECONDS]
  machine-secret [--mock] derive LABEL
  machine-secret [--mock] describe
  machine-secret [--mock] clear

ENVIRONMENT:
  {ENV_KEEPER_STATE}  Persistent SEP state directory on @machine
                      (default: /var/lib/rouge/machine/keeper/apple)
"
    );
    #[cfg(not(feature = "mock"))]
    eprintln!(
        "\
machine-secret (apple-sep backend)

USAGE:
  machine-secret probe [--wait SECONDS]
  machine-secret derive LABEL
  machine-secret describe
  machine-secret clear

ENVIRONMENT:
  {ENV_KEEPER_STATE}  Persistent SEP state directory on @machine
                      (default: /var/lib/rouge/machine/keeper/apple)
"
    );
}

#[cfg(feature = "mock")]
fn build_transport(mock: bool, state_dir: &std::path::Path) -> Box<dyn SepTransport> {
    if mock {
        let m = MockSepTransport::new();
        if let Some(s) = state_dir.to_str() {
            m.set_state_dir(s);
        }
        Box::new(m)
    } else {
        Box::new(LinuxSepTransport::new())
    }
}

fn main() -> ExitCode {
    #[cfg(feature = "mock")]
    let (raw_args, mock) = {
        let mut args: Vec<String> = env::args().skip(1).collect();
        let mut mock = false;
        args.retain(|a| {
            if a == "--mock" {
                mock = true;
                false
            } else {
                true
            }
        });
        (args, mock)
    };
    #[cfg(not(feature = "mock"))]
    let raw_args: Vec<String> = env::args().skip(1).collect();

    let Some(cmd) = raw_args.first().map(String::as_str) else {
        usage();
        return ExitCode::from(2);
    };
    let rest = &raw_args[1..];
    let state_dir = resolve_keeper_state_dir();

    #[cfg(feature = "mock")]
    let transport_owner = build_transport(mock, &state_dir);
    #[cfg(feature = "mock")]
    let transport: &dyn SepTransport = transport_owner.as_ref();

    #[cfg(not(feature = "mock"))]
    let transport_owner = LinuxSepTransport::new();
    #[cfg(not(feature = "mock"))]
    let transport: &dyn SepTransport = &transport_owner;

    match cmd {
        "probe" => {
            let mut wait_secs = DEFAULT_PROBE_WAIT_SECS;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--wait" => {
                        let Some(val) = rest.get(i + 1) else {
                            eprintln!("machine-secret probe: --wait requires a number of seconds");
                            return ExitCode::from(2);
                        };
                        match val.parse::<u64>() {
                            Ok(s) => wait_secs = s,
                            Err(_) => {
                                eprintln!("machine-secret probe: invalid --wait value: {val}");
                                return ExitCode::from(2);
                            }
                        }
                        i += 2;
                    }
                    other => {
                        eprintln!("machine-secret probe: unknown argument: {other}");
                        return ExitCode::from(2);
                    }
                }
            }
            let host = rouge_sep::machine_secret::LinuxHostEnv::new();
            let (outcome, msg) = probe(transport, &host, &state_dir, wait_secs);
            if outcome == rouge_sep::machine_secret::ProbeOutcome::Ready {
                println!("apple");
            } else {
                eprintln!("machine-secret probe: {msg}");
            }
            ExitCode::from(outcome.exit_code())
        }
        "derive" => {
            if rest.len() != 1 || rest[0].is_empty() {
                eprintln!("machine-secret derive: requires exactly one non-empty LABEL argument");
                return ExitCode::from(2);
            }
            let label = rest[0].as_bytes();
            match derive_label(transport, label) {
                Ok(secret) => {
                    let mut stdout = io::stdout().lock();
                    if let Err(e) = stdout.write_all(secret.as_slice()).and_then(|()| stdout.flush()) {
                        eprintln!("machine-secret derive: failed writing output: {e}");
                        return ExitCode::from(2);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    // Never log secret bytes; only emit the error class.
                    eprintln!("machine-secret derive: {e}");
                    ExitCode::from(2)
                }
            }
        }
        "describe" => {
            if !rest.is_empty() {
                eprintln!("machine-secret describe: unexpected arguments");
                return ExitCode::from(2);
            }
            let desc = describe(transport);
            print!("{}", desc.format_kv());
            ExitCode::SUCCESS
        }
        "clear" => {
            if !rest.is_empty() {
                eprintln!("machine-secret clear: unexpected arguments");
                return ExitCode::from(2);
            }
            match clear(transport) {
                Ok(_gen) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("machine-secret clear: {e}");
                    ExitCode::from(2)
                }
            }
        }
        "-h" | "--help" | "help" => {
            usage();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("machine-secret: unknown command: {other}");
            usage();
            ExitCode::from(2)
        }
    }
}
