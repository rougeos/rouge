// SPDX-License-Identifier: MIT
//! `/usr/libexec/rouge/variants/apple/machine-secret` (`rouge-machine-secret-apple`)
//!
//! Hardware-backed `machine-secret` keeper for Apple Silicon Macs (`apple-sep`),
//! implementing the `machine-secret` CLI contract (`os/docs/sealing.md` section 5):
//!
//! - `probe [--wait SECONDS]` -> exit 0 (ready), 1 (absent), 2 (present but broken/timed out)
//! - `derive LABEL`           -> writes exact 32 raw non-zero secret bytes directly to fd 1
//! - `describe`               -> prints canonical single-line `key=value` backend description
//! - `clear`                  -> rotates hardware identity keybag secret + machine key via `SEP_KEY_CLEAR`
//!                               (exit 0 done, 1 failure, 2 unsupported by driver)

use std::env;
use std::ffi::OsString;
use std::io;
use std::process::ExitCode;

use rouge_sep::machine_secret::{
    clear, derive_label, describe, probe, resolve_keeper_state_dir, LinuxHostEnv, ProbeOutcome,
    DEFAULT_PROBE_WAIT_SECS, ENV_KEEPER_STATE,
};
#[cfg(feature = "mock")]
use rouge_sep::machine_secret::{
    current_euid, validate_state_dir_owned_by, HardwareFamily, HostEnv,
};
#[cfg(feature = "mock")]
use rouge_sep::transport::MockSepTransport;
use rouge_sep::transport::{LinuxSepTransport, SepError, SepTransport};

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

fn parse_utf8_args(args: impl IntoIterator<Item = OsString>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (idx, arg) in args.into_iter().enumerate() {
        match arg.into_string() {
            Ok(s) => out.push(s),
            Err(_) => {
                return Err(format!("argument {} is not valid UTF-8", idx + 1));
            }
        }
    }
    Ok(out)
}

/// Writes `buf` directly to raw Unix file descriptor `fd` using POSIX `write(2)`,
/// handling `EINTR` and partial writes without buffering secret bytes in userspace.
#[cfg(unix)]
fn write_all_fd(fd: core::ffi::c_int, mut buf: &[u8]) -> io::Result<()> {
    extern "C" {
        fn write(fd: core::ffi::c_int, buf: *const core::ffi::c_void, count: usize) -> isize;
    }
    while !buf.is_empty() {
        // SAFETY: `buf.as_ptr()` is valid for `buf.len()` bytes during `write(2)`.
        let n = unsafe { write(fd, buf.as_ptr().cast(), buf.len()) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "write(2) returned 0 bytes",
            ));
        }
        buf = &buf[n as usize..];
    }
    Ok(())
}

#[cfg(not(unix))]
fn write_all_fd(_fd: core::ffi::c_int, buf: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut stdout = io::stdout().lock();
    stdout.write_all(buf)?;
    stdout.flush()
}

#[cfg(feature = "mock")]
struct MockCliHostEnv {
    expected_uid: u32,
}

#[cfg(feature = "mock")]
impl HostEnv for MockCliHostEnv {
    fn detect_hardware_family(&self) -> Result<HardwareFamily, String> {
        Ok(HardwareFamily::Apple)
    }

    fn validate_state_dir(&self, state_dir: &std::path::Path) -> Result<(), String> {
        validate_state_dir_owned_by(state_dir, self.expected_uid)
    }

    fn load_sep_module(
        &self,
        state_dir: &std::path::Path,
        _deadline: std::time::Instant,
    ) -> Result<(), String> {
        validate_state_dir_owned_by(state_dir, self.expected_uid)
    }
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
    let parsed_args = match parse_utf8_args(env::args_os().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("machine-secret: {e}");
            return ExitCode::from(2);
        }
    };

    #[cfg(feature = "mock")]
    let (raw_args, mock) = {
        let mut args = parsed_args;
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
    let raw_args = parsed_args;

    let Some(cmd) = raw_args.first().map(String::as_str) else {
        usage();
        return ExitCode::from(2);
    };
    if matches!(cmd, "-h" | "--help" | "help") {
        usage();
        return ExitCode::SUCCESS;
    }

    let rest = &raw_args[1..];
    let state_dir = match resolve_keeper_state_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("machine-secret: invalid {ENV_KEEPER_STATE}: {e}");
            let code = if cmd == "clear" { 1 } else { 2 };
            return ExitCode::from(code);
        }
    };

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
            #[cfg(feature = "mock")]
            let (outcome, msg) = if mock {
                let host = MockCliHostEnv {
                    expected_uid: current_euid(),
                };
                probe(transport, &host, &state_dir, wait_secs)
            } else {
                let host = LinuxHostEnv::new();
                probe(transport, &host, &state_dir, wait_secs)
            };
            #[cfg(not(feature = "mock"))]
            let (outcome, msg) = {
                let host = LinuxHostEnv::new();
                probe(transport, &host, &state_dir, wait_secs)
            };
            if outcome == ProbeOutcome::Ready {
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
                Ok(mut secret) => {
                    let write_res = write_all_fd(1, secret.as_slice());
                    secret.zeroize_now();
                    drop(secret);
                    if let Err(e) = write_res {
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
            match describe(transport).and_then(|d| d.format_kv().map_err(SepError::Protocol)) {
                Ok(kv) => {
                    print!("{kv}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("machine-secret describe: {e}");
                    ExitCode::from(2)
                }
            }
        }
        "clear" => {
            if !rest.is_empty() {
                eprintln!("machine-secret clear: unexpected arguments");
                return ExitCode::from(1);
            }
            match clear(transport) {
                Ok(_gen) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("machine-secret clear: {e}");
                    ExitCode::from(e.exit_code())
                }
            }
        }
        other => {
            eprintln!("machine-secret: unknown command: {other}");
            usage();
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k7_parse_utf8_args_accepts_valid_and_rejects_non_utf8() {
        let ok = parse_utf8_args([OsString::from("probe"), OsString::from("--wait"), OsString::from("1")]);
        assert_eq!(ok.unwrap(), vec!["probe", "--wait", "1"]);

        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            let bad = OsStr::from_bytes(b"\xff").to_os_string();
            assert!(parse_utf8_args([bad]).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn k8_write_all_fd_writes_exact_32_bytes_and_handles_ebadf() {
        use std::io::Read;
        use std::os::unix::io::FromRawFd;

        extern "C" {
            fn pipe(fds: *mut core::ffi::c_int) -> core::ffi::c_int;
            fn close(fd: core::ffi::c_int) -> core::ffi::c_int;
        }

        let mut fds = [-1 as core::ffi::c_int; 2];
        // SAFETY: `fds` is a valid 2-element array for `pipe(2)`.
        assert_eq!(unsafe { pipe(fds.as_mut_ptr()) }, 0);
        let payload = [0x42u8; 32];
        let write_res = write_all_fd(fds[1], &payload);
        // SAFETY: `fds[1]` is a valid open pipe write end.
        unsafe { close(fds[1]) };
        write_res.unwrap();

        // SAFETY: `fds[0]` is a valid open pipe read end owned by this test.
        let mut reader = unsafe { std::fs::File::from_raw_fd(fds[0]) };
        let mut got = Vec::new();
        reader.read_to_end(&mut got).unwrap();
        assert_eq!(got.as_slice(), &payload);

        // Invalid fd must return Err (EBADF)
        assert!(write_all_fd(-1, &payload).is_err());
    }
}
