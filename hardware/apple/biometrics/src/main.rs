// SPDX-License-Identifier: GPL-3.0-only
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
use rouge_biometrics_apple::lid::spawn_system_lid_watcher;
use rouge_biometrics_apple::protocol;
use rouge_biometrics_apple::service::{
    create_nonblocking_pipe, serve_no_sensor, Service, NO_SENSOR_IDLE_TIMEOUT, SLOTS_PER_UID,
    SLOTS_TOTAL,
};
use rouge_biometrics_apple::uapi;

static SIG_PIPE_TX: AtomicI32 = AtomicI32::new(-1);

#[cfg(target_os = "linux")]
#[inline]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__errno_location()
}

#[cfg(target_os = "macos")]
#[inline]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__error()
}

extern "C" fn on_term_signal(_sig: libc::c_int) {
    let fd = SIG_PIPE_TX.load(Ordering::Relaxed);
    if fd >= 0 {
        let byte: u8 = 1;
        // SAFETY: async-signal-safe write(2) preserving errno across the signal handler.
        unsafe {
            let ep = errno_ptr();
            let saved = *ep;
            let _ = libc::write(fd, (&byte as *const u8).cast(), 1);
            *ep = saved;
        }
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

    let sig_rx = match install_signal_pipe() {
        Ok(rx) => rx,
        Err(e) => {
            eprintln!("rouge-apple-biometrics: signal pipe: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Only ErrorKind::NotFound means no sensor; any other error (e.g. EACCES or
    // non-chardev node) fails startup non-zero instead of lying NoSensor.
    let dev_path = Path::new(uapi::DEVICE_PATH);
    match device_node_present(dev_path) {
        Ok(true) => {}
        Ok(false) => {
            match serve_no_sensor(
                &listener,
                dev_path,
                NO_SENSOR_IDLE_TIMEOUT,
                Some(sig_rx.as_raw_fd()),
            ) {
                Ok(()) => return ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("rouge-apple-biometrics: {}: {e}", dev_path.display());
                    return ExitCode::FAILURE;
                }
            }
        }
        Err(e) => {
            eprintln!("rouge-apple-biometrics: {}: {e}", dev_path.display());
            return ExitCode::FAILURE;
        }
    }

    let svc = Arc::new(Service::new(Arc::new(SepBioBackend::new())));

    // Dedicated signal watcher: spawn BEFORE lid-watcher startup so SIGTERM /
    // SIGINT are handled immediately at every stage. Stops accepting new calls,
    // cancels any active capture via IOC_CANCEL, wakes any initial lid probe
    // wait, waits up to 8 s for all in-flight handlers and captures to finish,
    // then invalidates the device handle and exits 0.
    let sig_svc = Arc::clone(&svc);
    if let Err(e) = thread::Builder::new().name("sig-watch".into()).spawn(move || {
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
                if !sig_svc.wait_idle(Duration::from_secs(8)) {
                    eprintln!(
                        "rouge-apple-biometrics: shutdown drain timed out after 8s; exiting"
                    );
                }
                sig_svc.invalidate_backend();
                std::process::exit(0);
            }
        }
    }) {
        eprintln!("rouge-apple-biometrics: signal watcher: {e}");
        return ExitCode::FAILURE;
    }

    // Watch org.freedesktop.login1.Manager.LidClosed over the system bus.
    // Service starts fail-closed (LidState::Unknown) and refuses Verify/Enroll
    // whenever the lid is closed or the lid state is unknown. Attach immediately
    // without blocking startup so Status/ListEnrolled/Delete/DeleteAll respond
    // right away; Verify/Enroll waits briefly only if the initial probe is still
    // in progress.
    let lid_svc = Arc::clone(&svc);
    match spawn_system_lid_watcher(
        move |state| lid_svc.set_lid_state(state),
        |line| eprintln!("{line}"),
    ) {
        Ok(lid_handle) => {
            svc.attach_lid_watcher(lid_handle);
        }
        Err(e) => {
            eprintln!(
                "rouge-apple-biometrics: lid watcher spawn failed ({e}); lid state unknown, refusing Verify/Enroll"
            );
        }
    }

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
