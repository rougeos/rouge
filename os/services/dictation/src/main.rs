// SPDX-License-Identifier: GPL-3.0-only
//! Binary entry point for `rouge-dictation` (socket-activated daemon and
//! `--worker` 1-shot subprocess).

use rouge_dictation::worker::run_worker_cli;

#[cfg(target_os = "linux")]
fn run_daemon() -> ! {
    use rouge_dictation::ipc::refusal_frame;
    use rouge_dictation::policy::VerifiedCaller;
    use rouge_dictation::{log, DictationService, ServiceConfig};
    use std::sync::Arc;

    // Fixed thread pool: 1 accept thread + (PER_UID + TOTAL = 6) serve threads
    // + at most 1 active 1-shot worker (up to 4 NEON threads) <= 12 < TasksMax=16.
    const PER_UID: usize = 2;
    const TOTAL: usize = 4;

    let listener = match rouge_peer::listen_activated() {
        Ok(l) => l,
        Err(e) => {
            log!("rouge-dictation: socket activation failed: {e}");
            std::process::exit(1);
        }
    };
    let svc = Arc::new(DictationService::new(ServiceConfig::default()));
    let slots = rouge_peer::Slots::new(PER_UID, TOTAL);
    let refusal = refusal_frame();

    if !rouge_dictation::screen::is_loaded() {
        log!("rouge-dictation: libsystemd active-seat lookup unavailable; non-root callers will be refused");
    }
    log!("rouge-dictation: ready");
    let err = rouge_peer::serve(&listener, &slots, refusal, move |stream, caller| {
        svc.handle_connection(stream, VerifiedCaller::from(&caller));
    });
    log!("rouge-dictation: accept loop stopped: {err}");
    std::process::exit(1);
}

#[cfg(not(target_os = "linux"))]
fn run_daemon() -> ! {
    rouge_dictation::log!(
        "rouge-dictation: daemon mode requires Linux systemd socket activation"
    );
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--worker") {
        std::process::exit(run_worker_cli(&args));
    }
    run_daemon();
}
