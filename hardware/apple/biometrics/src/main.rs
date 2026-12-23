// SPDX-License-Identifier: MIT
//! `rouge-biometrics-apple`: Root-only Apple Silicon Touch ID Varlink service
//! (`com.rougeos.Biometrics`) over `/dev/sep-bio` v5 and `rouge-peer`.

use std::env;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use rouge_peer::Slots;

use rouge_biometrics_apple::backend::{device_node_present, SepBioBackend};
use rouge_biometrics_apple::protocol;
use rouge_biometrics_apple::service::{
    create_nonblocking_pipe, serve_no_sensor, Service, SLOTS_PER_UID, SLOTS_TOTAL,
};
use rouge_biometrics_apple::uapi;

static SIG_PIPE_TX: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_term_signal(_sig: libc::c_int) {
    let fd = SIG_PIPE_TX.load(Ordering::Relaxed);
    if fd >= 0 {
        let byte: u8 = 1;
        // SAFETY: async-signal-safe write(2) of 1 byte to a non-blocking self-pipe.
        let _ = unsafe { libc::write(fd, (&byte as *const u8).cast(), 1) };
    }
}

fn install_signal_pipe() -> std::io::Result<OwnedFd> {
    let (rx, tx) = create_nonblocking_pipe()?;
    let tx_raw: RawFd = tx.as_raw_fd();
    // Leak tx intentionally so the signal handler always targets a valid fd
    // for the lifetime of the process.
    std::mem::forget(tx);
    SIG_PIPE_TX.store(tx_raw, Ordering::Release);

    // SAFETY: installing a minimal async-signal-safe handler for SIGTERM/SIGINT.
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = on_term_signal as *const () as usize;
        sa.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut sa.sa_mask);
        let _ = libc::sigaction(libc::SIGTERM, &sa, std::ptr::null_mut());
        let _ = libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    Ok(rx)
}

#[cfg(target_os = "linux")]
fn disable_core_dumps() {
    // SAFETY: `PR_SET_DUMPABLE` with value `0` disables core dumps and ptrace attach.
    unsafe {
        let _ = libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
    }
}

#[cfg(not(target_os = "linux"))]
fn disable_core_dumps() {}

fn main() -> ExitCode {
    disable_core_dumps();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("rouge-biometrics-apple {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!(
            "rouge-biometrics-apple — Root-only Apple Silicon Touch ID Varlink service (com.rougeos.Biometrics)\n\
             Start via rouge-apple-biometrics.socket (systemd socket activation)."
        );
        return ExitCode::SUCCESS;
    }

    let listener = match rouge_peer::listen_activated() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rouge-apple-biometrics: the socket: {e}");
            return ExitCode::FAILURE;
        }
    };

    // If /dev/sep-bio is absent at startup, systemd's DeviceAllow=/dev/sep-bio rw
    // will not admit the device node into this cgroup if it appears later. Drain
    // waiting callers immediately with NoSensor (never blocking 90 s on a device
    // unit) and exit 0 so the socket stays listening and starts fresh on the next call.
    if !device_node_present(Path::new(uapi::DEVICE_PATH)) {
        serve_no_sensor(&listener);
        return ExitCode::SUCCESS;
    }

    let sig_rx = match install_signal_pipe() {
        Ok(rx) => rx,
        Err(e) => {
            eprintln!("rouge-apple-biometrics: signal pipe: {e}");
            return ExitCode::FAILURE;
        }
    };

    let svc = Arc::new(Service::new(Arc::new(SepBioBackend::new())));

    // Dedicated signal watcher: wakes immediately on SIGTERM/SIGINT, cancels
    // any active capture cleanly via IOC_CANCEL, waits briefly for idle, exits 0.
    let sig_svc = Arc::clone(&svc);
    let _ = thread::Builder::new()
        .name("sig-watch".into())
        .spawn(move || {
            let mut pfd = libc::pollfd {
                fd: sig_rx.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            loop {
                // SAFETY: valid single pollfd on owned signal pipe read end.
                let rc = unsafe { libc::poll(&mut pfd, 1, -1) };
                if rc > 0 && pfd.revents != 0 {
                    eprintln!("rouge-apple-biometrics: stopping on signal");
                    sig_svc.request_shutdown();
                    let _ = sig_svc.wait_idle(Duration::from_secs(2));
                    std::process::exit(0);
                }
            }
        });

    let slots = Slots::new(SLOTS_PER_UID, SLOTS_TOTAL);
    eprintln!("rouge-apple-biometrics: ready");
    let err = rouge_peer::serve(
        &listener,
        &slots,
        protocol::error_json("NotAllowed").into_bytes(),
        move |s, c| svc.handle_connection(s, c),
    );
    eprintln!("rouge-apple-biometrics: accepting; stopping: {err}");
    ExitCode::FAILURE
}
