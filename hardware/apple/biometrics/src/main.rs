// SPDX-License-Identifier: MIT
//! `rouge-biometrics-apple`: Standalone Apple Silicon Touch ID D-Bus daemon
//! (`io.rouge.Biometrics`) backed directly by Linux 7.4.0's `/dev/sep-bio` v5
//! ioctl interface.

use std::env;
use std::process::ExitCode;
use std::sync::Arc;

use rouge_biometrics_apple::backend::{BiometricsBackend, SepBioBackend};
use rouge_biometrics_apple::daemon::{install_signal_handlers, run_daemon};
use rouge_biometrics_apple::dbus::DbusAddress;

#[cfg(target_os = "linux")]
fn disable_core_dumps() {
    const PR_SET_DUMPABLE: core::ffi::c_int = 4;
    extern "C" {
        fn prctl(option: core::ffi::c_int, ...) -> core::ffi::c_int;
    }
    // SAFETY: `PR_SET_DUMPABLE` with value `0` disables core dumps and ptrace attach.
    unsafe {
        let _ = prctl(PR_SET_DUMPABLE, 0 as core::ffi::c_ulong, 0, 0, 0);
    }
}

#[cfg(not(target_os = "linux"))]
fn disable_core_dumps() {}

fn usage() {
    #[cfg(not(feature = "mock"))]
    eprintln!(
        "\
rouge-biometrics-apple — Apple Silicon Touch ID D-Bus Service (io.rouge.Biometrics)

USAGE:
  rouge-biometrics-apple [OPTIONS]

OPTIONS:
  --address <ADDR>      D-Bus address (default: $DBUS_SYSTEM_BUS_ADDRESS or unix:path=/run/dbus/system_bus_socket)
  -V, --version         Print version information
  -h, --help            Print this help message
"
    );

    #[cfg(feature = "mock")]
    eprintln!(
        "\
rouge-biometrics-apple — Apple Silicon Touch ID D-Bus Service (io.rouge.Biometrics)

USAGE:
  rouge-biometrics-apple [OPTIONS]

OPTIONS:
  --address <ADDR>      D-Bus address (default: $DBUS_SYSTEM_BUS_ADDRESS or unix:path=/run/dbus/system_bus_socket)
  --mock                Run with in-process mock biometrics backend
  --mock-external       With --mock, attach external Touch ID sensor
  --self-test           Run end-to-end UNIX-socket D-Bus self-test
  -V, --version         Print version information
  -h, --help            Print this help message
"
    );
}

fn take_opt(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn main() -> ExitCode {
    disable_core_dumps();
    install_signal_handlers();

    let args: Vec<String> = env::args().skip(1).collect();

    if has_flag(&args, "-h") || has_flag(&args, "--help") {
        usage();
        return ExitCode::SUCCESS;
    }

    if has_flag(&args, "-V") || has_flag(&args, "--version") {
        println!("rouge-biometrics-apple {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    #[cfg(feature = "mock")]
    if has_flag(&args, "--self-test") {
        match rouge_biometrics_apple::daemon::mock_broker::run_self_test() {
            Ok(rep) => {
                println!(
                    "ROUGE_BIOMETRICS_SELFTEST status=PASS checks={} progress={} abstract_socket={}",
                    rep.checks_passed, rep.enroll_progress_seen, rep.abstract_socket_ok
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("ROUGE_BIOMETRICS_SELFTEST status=FAIL error=\"{e}\"");
                return ExitCode::FAILURE;
            }
        }
    }

    let addr = match take_opt(&args, "--address") {
        Some(raw) => match DbusAddress::parse(&raw) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("rouge-biometrics-apple: invalid --address: {e}");
                return ExitCode::from(2);
            }
        },
        None => match DbusAddress::system_default() {
            Ok(a) => a,
            Err(e) => {
                eprintln!("rouge-biometrics-apple: failed resolving system bus address: {e}");
                return ExitCode::from(2);
            }
        },
    };

    #[cfg(feature = "mock")]
    if has_flag(&args, "--mock") {
        let mock = rouge_biometrics_apple::backend::mock::MockBiometricsBackend::new();
        if has_flag(&args, "--mock-external") {
            mock.set_external_sensor(true);
        }
        let resolver = Arc::new(rouge_biometrics_apple::auth::MockPeerResolver::with_default_root());
        if let Err(e) = rouge_biometrics_apple::daemon::run_daemon_with_resolver(
            &addr,
            Arc::new(mock),
            resolver,
        ) {
            eprintln!("rouge-biometrics-apple: daemon exited with error: {e}");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    let backend: Arc<dyn BiometricsBackend> = Arc::new(SepBioBackend::new());
    if let Err(e) = run_daemon(&addr, backend) {
        eprintln!("rouge-biometrics-apple: daemon exited with error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
