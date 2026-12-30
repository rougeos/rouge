// SPDX-License-Identifier: GPL-3.0-only
//! End-to-end Varlink integration tests for `com.rougeos.Biometrics` over real
//! Unix domain sockets (requires `--features mock`).

use std::io::Read;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rouge_peer::{read_message, write_message};

use rouge_biometrics_apple::backend::mock::{
    MockBiometricsBackend, MockEnrollOutcome, MockVerifyOutcome,
};
use rouge_biometrics_apple::backend::{
    clock_boottime_ns, clock_monotonic_ns, read_random_bytes, BackendError,
};
use rouge_biometrics_apple::lid::{
    run_lid_watcher_with_conn, spawn_socket_lid_watcher, LidState, CALL_TIMEOUT,
};
use rouge_biometrics_apple::protocol::{
    DeleteAllReply, EmptyReply, EnrollDoneReply, EnrollProgressReply, ErrorReply,
    ListEnrolledReply, StatusReply, VerifyDoneReply, VerifyRetryReply, MESSAGE_MAX,
};
use rouge_biometrics_apple::service::{create_nonblocking_pipe, signal_pipe, Service};

const TIMEOUT: Duration = Duration::from_secs(5);

fn call_once(svc: &Arc<Service>, req_json: &str, is_root: bool) -> Vec<u8> {
    let (mut client, server) = UnixStream::pair().unwrap();
    let s = Arc::clone(svc);
    let handle = thread::spawn(move || s.handle_stream_as(server, is_root));
    if !req_json.is_empty() {
        let _ = write_message(&mut client, req_json.as_bytes(), TIMEOUT);
    }
    let reply = read_message(&mut client, MESSAGE_MAX, TIMEOUT).unwrap();
    handle.join().unwrap();
    reply
}

fn call_stream(svc: &Arc<Service>, req_json: &str) -> Vec<Vec<u8>> {
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(TIMEOUT)).unwrap();
    let s = Arc::clone(svc);
    let handle = thread::spawn(move || s.handle_stream_as(server, true));
    write_message(&mut client, req_json.as_bytes(), TIMEOUT).unwrap();

    let mut frames = Vec::new();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    'outer: loop {
        while let Some(pos) = buf.iter().position(|&b| b == 0) {
            let msg: Vec<u8> = buf.drain(..pos).collect();
            buf.remove(0);
            let has_continues = std::str::from_utf8(&msg)
                .map(|t| t.contains("\"continues\":true"))
                .unwrap_or(false);
            frames.push(msg);
            if !has_continues {
                break 'outer;
            }
        }
        match client.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    handle.join().unwrap();
    frames
}

#[test]
fn e2e_status_honest_no_sensor_enroll_verify_delete_and_log_hygiene() {
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_cb = Arc::clone(&logs);
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::with_logger(
        mock.clone(),
        Arc::new(move |line| {
            logs_cb.lock().unwrap().push(line.to_string());
        }),
    ));
    svc.set_open_lid_for_test();

    // 1. Honest status when device is unavailable -> NoSensor (never fabricated default).
    mock.set_device_available(false);
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.NoSensor");
    mock.set_device_available(true);

    // 2. Normal Status.
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let st: StatusReply = serde_json::from_slice(&raw).unwrap();
    assert!(st.parameters.sensor_present);
    assert_eq!(st.parameters.enrolled_count, 0);
    assert!(!st.parameters.busy);
    assert!(!st.parameters.locked_out);

    // 3. Item 4: Status with no cache returns Busy directly when device returns EBUSY.
    mock.set_status_ebusy(true);
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Busy");
    mock.set_status_ebusy(false);

    // 4. Verify with 0 enrolled prints -> immediate NotFound WITHOUT touching sensor (#4414 #2).
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.NotFound");
    assert_eq!(mock.verify_start_calls(), 0);

    // 5. Enroll with streaming progress/retry (`continues: true`) + final completion.
    let secret_label = "MySecretThumbLabel99";
    mock.push_enroll_outcome(MockEnrollOutcome::DuplicateRetries);
    let frames = call_stream(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Enroll","parameters":{{"uid":1000,"label":"{secret_label}"}},"more":true}}"#
        ),
    );
    assert!(frames.len() >= 2);
    let last_str = std::str::from_utf8(frames.last().unwrap()).unwrap();
    assert!(!last_str.contains("\"continues\":"));
    let done: EnrollDoneReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(done.parameters.uid, 1000);
    assert_eq!(done.parameters.status, "completed");
    let enrolled_id = done.parameters.id.clone();
    assert_eq!(enrolled_id.len(), 32);
    // Intermediate progress frame must carry continues: true.
    let first: EnrollProgressReply = serde_json::from_slice(&frames[0]).unwrap();
    assert!(first.continues);

    // Enroll second & third print to reach capacity = 3.
    let frames2 = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Left Index"},"more":true}"#,
    );
    let done2: EnrollDoneReply = serde_json::from_slice(frames2.last().unwrap()).unwrap();
    assert_eq!(done2.parameters.status, "completed");
    let enrolled_id2 = done2.parameters.id.clone();

    let frames3 = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1001,"label":"Other User"},"more":true}"#,
    );
    let done3: EnrollDoneReply = serde_json::from_slice(frames3.last().unwrap()).unwrap();
    assert_eq!(done3.parameters.status, "completed");

    // ListEnrolled(1000) returns only UID 1000's 2 prints.
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list1000: ListEnrolledReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(list1000.parameters.uid, 1000);
    assert_eq!(list1000.parameters.fingerprints.len(), 2);

    // 6. Verify with intermediate retry (`continues: true`) + single terminal reply (NO `matched` boolean!).
    mock.push_verify_outcome(MockVerifyOutcome::RetryThen {
        guidance: "too-fast".into(),
        next: Box::new(MockVerifyOutcome::Match(Some(enrolled_id.clone()))),
    });
    let vframes = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    assert_eq!(vframes.len(), 2);
    let vretry: VerifyRetryReply = serde_json::from_slice(&vframes[0]).unwrap();
    assert!(vretry.continues);
    assert_eq!(vretry.parameters.status, "retry");
    assert_eq!(vretry.parameters.guidance, "too-fast");
    let vdone_str = std::str::from_utf8(&vframes[1]).unwrap();
    assert!(!vdone_str.contains("\"matched\":"));
    assert!(!vdone_str.contains("\"continues\":"));
    let vdone: VerifyDoneReply = serde_json::from_slice(&vframes[1]).unwrap();
    assert_eq!(vdone.parameters.uid, 1000);
    assert_eq!(vdone.parameters.status, "matched");
    assert_eq!(vdone.parameters.id, enrolled_id);

    // 7. Verify without `more: true` does not queue or emit intermediate retry frames.
    mock.push_verify_outcome(MockVerifyOutcome::RetryThen {
        guidance: "clean".into(),
        next: Box::new(MockVerifyOutcome::NoMatch),
    });
    let vframes_single = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000}}"#,
    );
    assert_eq!(vframes_single.len(), 1);
    let vdone_nomatch: VerifyDoneReply = serde_json::from_slice(&vframes_single[0]).unwrap();
    assert_eq!(vdone_nomatch.parameters.status, "no_match");

    // 8. Enroll capacity full returns terminal "status": "full".
    let full_frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Fourth"},"more":true}"#,
    );
    assert_eq!(full_frames.len(), 1);
    let full_done: EnrollDoneReply = serde_json::from_slice(&full_frames[0]).unwrap();
    assert_eq!(full_done.parameters.status, "full");

    // 9. Delete one print, wrong UID fails NotFound, DeleteAll returns exact count.
    let raw = call_once(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Delete","parameters":{{"uid":1000,"id":"{enrolled_id}"}}}}"#
        ),
        true,
    );
    let _: EmptyReply = serde_json::from_slice(&raw).unwrap();

    let raw = call_once(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Delete","parameters":{{"uid":1001,"id":"{enrolled_id2}"}}}}"#
        ),
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.NotFound");

    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":1000}}"#,
        true,
    );
    let del_all: DeleteAllReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(del_all.parameters.deleted, 1);

    // 10. Log hygiene (#4414 #4): NEVER log finger IDs or labels — ONLY numeric uid & status!
    let captured = logs.lock().unwrap();
    assert!(!captured.is_empty());
    for line in captured.iter() {
        assert!(!line.contains(secret_label), "log leaked label: {line}");
        assert!(!line.contains(&enrolled_id), "log leaked ID: {line}");
        assert!(!line.contains(&enrolled_id2), "log leaked ID: {line}");
    }
    assert!(captured
        .iter()
        .any(|l| l.contains("uid=1000") && l.contains("status=matched")));
    assert!(captured
        .iter()
        .any(|l| l.contains("uid=1000") && l.contains("status=completed")));
}

#[test]
fn e2e_non_root_refused_before_reading_any_byte() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock));

    let (mut client, server) = UnixStream::pair().unwrap();
    let s = Arc::clone(&svc);
    let handle = thread::spawn(move || s.handle_stream_as(server, false));
    let reply = read_message(&mut client, MESSAGE_MAX, Duration::from_secs(1)).unwrap();
    handle.join().unwrap();
    let err: ErrorReply = serde_json::from_slice(&reply).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.NotAllowed");

    #[cfg(target_os = "linux")]
    if unsafe { libc::geteuid() } != 0 {
        use std::os::fd::AsFd;
        let (mut c2, s2) = UnixStream::pair().unwrap();
        if let Ok(caller) = rouge_peer::caller(s2.as_fd()) {
            let s = Arc::clone(&svc);
            let h = thread::spawn(move || s.handle_connection(s2, caller));
            let r = read_message(&mut c2, MESSAGE_MAX, Duration::from_secs(1)).unwrap();
            h.join().unwrap();
            let err: ErrorReply = serde_json::from_slice(&r).unwrap();
            assert_eq!(err.error, "com.rougeos.Biometrics.NotAllowed");
        }
    }
}

#[test]
fn e2e_strict_json_and_uid_zero_rejected_in_every_method() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock));

    for bad in [
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{"extra":1}}"#,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":null}"#,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":[]}"#,
        r#"["com.rougeos.Biometrics.Status",{}]"#,
        r#"{"method":"com.rougeos.Biometrics.Status","oneway":true}"#,
        r#"{"method":"com.rougeos.Biometrics.Status","upgrade":true}"#,
        r#"{"method":"com.rougeos.Biometrics.Status","more":true}"#,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000,"uid":1001},"more":true}"#,
        // Item 9: uid == 0 refused with InvalidParameter in EVERY method!
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":0}}"#,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":0},"more":true}"#,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":0,"label":"Root"},"more":true}"#,
        r#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":0,"id":"00000000000000000000000000000001"}}"#,
        r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":0}}"#,
    ] {
        let raw = call_once(&svc, bad, true);
        let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
        assert_eq!(
            err.error, "com.rougeos.Biometrics.InvalidParameter",
            "expected InvalidParameter for {bad}"
        );
    }
}

#[test]
fn e2e_cancel_before_commit_race_never_reports_matched_and_runs_ioc_cancel() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // (a) Cancel right before commit after Verify already returned Ok(matched):
    //     MUST return "cancelled", NEVER "matched", and skip redundant IOC_CANCEL.
    let at_commit = Arc::new(Barrier::new(2));
    let allow_commit = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&at_commit);
    let b2 = Arc::clone(&allow_commit);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));

    let s = Arc::clone(&svc);
    let call_thread = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });

    at_commit.wait();
    let flag = svc.active_cancel_flag().expect("capture must be active");
    svc.request_cancel(&flag);
    allow_commit.wait();

    let frames = call_thread.join().unwrap();
    svc.set_before_commit_hook(None);

    assert_eq!(frames.len(), 1);
    let done: VerifyDoneReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(done.parameters.uid, 1000);
    assert_eq!(done.parameters.status, "cancelled");
    assert!(done.parameters.id.is_empty());
    assert_eq!(mock.cancel_calls(), 0);
    assert_eq!(mock.invalidate_calls(), 0);

    // (b) Interrupted in-flight Verify where IOC_CANCEL fails MUST invalidate fd.
    mock.fail_next_cancel();
    mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
    let s2 = Arc::clone(&svc);
    let call_thread2 = thread::spawn(move || {
        call_stream(
            &s2,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    while svc.active_cancel_flag().is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    let flag2 = svc.active_cancel_flag().expect("capture must be active");
    svc.request_cancel(&flag2);
    let frames2 = call_thread2.join().unwrap();
    let done2: VerifyDoneReply = serde_json::from_slice(&frames2[0]).unwrap();
    assert_eq!(done2.parameters.status, "cancelled");
    assert!(mock.cancel_calls() >= 1);
    assert!(mock.invalidate_calls() >= 1);
}

#[test]
fn e2e_item2_shutdown_cancels_before_invalidating_fd() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
    let s = Arc::clone(&svc);
    let call_thread = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });

    thread::sleep(Duration::from_millis(50));
    svc.request_shutdown();
    assert!(svc.wait_idle(Duration::from_secs(2)));
    svc.invalidate_backend();

    let frames = call_thread.join().unwrap();
    let done: VerifyDoneReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(done.parameters.status, "cancelled");

    let evs = mock.events();
    let first_cancel = evs.iter().position(|&e| e == "cancel").expect("cancel ran");
    let first_inv = evs
        .iter()
        .position(|&e| e == "invalidate")
        .expect("invalidate ran");
    assert!(
        first_cancel < first_inv,
        "cancel MUST run before invalidate during shutdown, got: {evs:?}"
    );
}

#[test]
fn e2e_peer_disconnect_and_write_error_cancel_promptly() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // 1. Peer disconnect cancels promptly.
    mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
    let (mut client, server) = UnixStream::pair().unwrap();
    let s = Arc::clone(&svc);
    let handler = thread::spawn(move || s.handle_stream_as(server, true));
    write_message(
        &mut client,
        br#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        TIMEOUT,
    )
    .unwrap();

    thread::sleep(Duration::from_millis(50));
    let st_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let st: StatusReply = serde_json::from_slice(&st_raw).unwrap();
    assert!(st.parameters.busy);

    let busy_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    );
    let busy_err: ErrorReply = serde_json::from_slice(&busy_raw).unwrap();
    assert_eq!(busy_err.error, "com.rougeos.Biometrics.Busy");

    let t0 = Instant::now();
    drop(client);
    handler.join().unwrap();
    assert!(svc.wait_idle(Duration::from_secs(1)));
    assert!(t0.elapsed() < Duration::from_millis(800));
    assert!(mock.cancel_calls() >= 1);

    // 2. B3: write_message error on progress cancels capture immediately.
    let before_cancels = mock.cancel_calls();
    mock.push_verify_outcome(MockVerifyOutcome::RetryThen {
        guidance: "center".into(),
        next: Box::new(MockVerifyOutcome::SlowWaitMs(10_000)),
    });
    let (mut c2, s2) = UnixStream::pair().unwrap();
    let svc2 = Arc::clone(&svc);
    let h2 = thread::spawn(move || svc2.handle_stream_as(s2, true));
    write_message(
        &mut c2,
        br#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        TIMEOUT,
    )
    .unwrap();
    let t1 = Instant::now();
    c2.shutdown(Shutdown::Read).unwrap();
    h2.join().unwrap();
    assert!(svc.wait_idle(Duration::from_secs(1)));
    assert!(t1.elapsed() < Duration::from_millis(800));
    assert!(mock.cancel_calls() > before_cancels);
}

#[test]
fn e2e_item5_and_item6_short_op_serialization_and_graceful_shutdown_wait() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // Block ListEnrolled mid-flight on a barrier.
    let entered = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&entered);
    let b2 = Arc::clone(&release);
    mock.set_short_op_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));

    let s = Arc::clone(&svc);
    let list_thread = thread::spawn(move || {
        call_once(
            &s,
            r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
            true,
        )
    });

    entered.wait();

    // Item 5: while ListEnrolled holds the slot, concurrent Status, DeleteAll, and Verify all get Busy!
    for req in [
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":1000}}"#,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    ] {
        let raw = call_once(&svc, req, true);
        let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
        assert_eq!(err.error, "com.rougeos.Biometrics.Busy", "expected Busy for {req}");
    }

    // Item 6: request_shutdown + wait_idle MUST block until in-flight non-capture handler finishes,
    // and any new call arriving after shutdown is rejected immediately!
    svc.request_shutdown();
    assert!(
        !svc.wait_idle(Duration::from_millis(50)),
        "wait_idle must wait for in-flight non-capture handler"
    );
    let rejected_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let rejected: ErrorReply = serde_json::from_slice(&rejected_raw).unwrap();
    assert_eq!(rejected.error, "com.rougeos.Biometrics.Internal");

    // Release ListEnrolled -> completes cleanly and wait_idle succeeds!
    release.wait();
    let list_raw = list_thread.join().unwrap();
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert_eq!(list.parameters.fingerprints.len(), 1);
    assert!(svc.wait_idle(Duration::from_secs(1)));
    mock.set_short_op_hook(None);
}

#[test]
fn e2e_worker_panic_is_contained_by_catch_unwind_and_recovers() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    mock.push_verify_outcome(MockVerifyOutcome::Panic);
    let frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    assert_eq!(frames.len(), 1);
    let done: VerifyDoneReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(done.parameters.status, "failed");
    assert!(mock.cancel_calls() >= 1);
    assert!(svc.wait_idle(Duration::from_secs(1)));

    mock.push_enroll_outcome(MockEnrollOutcome::Panic);
    let eframes = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Thumb"},"more":true}"#,
    );
    assert_eq!(eframes.len(), 1);
    let edone: EnrollDoneReply = serde_json::from_slice(&eframes[0]).unwrap();
    assert_eq!(edone.parameters.status, "failed");
    assert!(svc.wait_idle(Duration::from_secs(1)));

    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let ok_frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let ok_done: VerifyDoneReply = serde_json::from_slice(&ok_frames[0]).unwrap();
    assert_eq!(ok_done.parameters.status, "matched");
}

#[test]
fn e2e_item3_cancelled_enroll_cleans_up_leftover_and_reports_leftover_on_ebusy_failure() {
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_cb = Arc::clone(&logs);
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::with_logger(
        mock.clone(),
        Arc::new(move |line| {
            logs_cb.lock().unwrap().push(line.to_string());
        }),
    ));
    svc.set_open_lid_for_test();

    // (a) Cancel right before commit after kernel STATE_DONE -> leftover deleted, reply is "cancelled".
    let at_commit = Arc::new(Barrier::new(2));
    let allow_commit = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&at_commit);
    let b2 = Arc::clone(&allow_commit);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);

    let s = Arc::clone(&svc);
    let t1 = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"CancelledAfterDone"},"more":true}"#,
        )
    });
    at_commit.wait();
    let flag = svc.active_cancel_flag().expect("enroll active");
    svc.request_cancel(&flag);
    allow_commit.wait();

    let frames = t1.join().unwrap();
    svc.set_before_commit_hook(None);
    let done: EnrollDoneReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(done.parameters.status, "cancelled");
    assert!(done.parameters.id.is_empty());

    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&raw).unwrap();
    assert!(list.parameters.fingerprints.is_empty());

    // (b) Same when cleanup exhausts EBUSY retries -> final reply MUST be "status": "leftover"
    //     (NOT "cancelled") and logs ONLY uid + status=leftover (no label or finger ID)!
    let at_commit2 = Arc::new(Barrier::new(2));
    let allow_commit2 = Arc::new(Barrier::new(2));
    let c1 = Arc::clone(&at_commit2);
    let c2 = Arc::clone(&allow_commit2);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        c1.wait();
        c2.wait();
    })));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);
    mock.fail_next_cleanup(BackendError::Busy);

    let secret_label = "SecretLeftoverLabel77";
    let s2 = Arc::clone(&svc);
    let t2 = thread::spawn(move || {
        call_stream(
            &s2,
            &format!(
                r#"{{"method":"com.rougeos.Biometrics.Enroll","parameters":{{"uid":1000,"label":"{secret_label}"}},"more":true}}"#
            ),
        )
    });
    at_commit2.wait();
    let flag2 = svc.active_cancel_flag().expect("enroll active");
    svc.request_cancel(&flag2);
    allow_commit2.wait();

    let frames2 = t2.join().unwrap();
    svc.set_before_commit_hook(None);
    let done2: EnrollDoneReply = serde_json::from_slice(frames2.last().unwrap()).unwrap();
    assert_eq!(
        done2.parameters.status, "leftover",
        "failed aborted-enroll cleanup MUST report status=leftover to caller"
    );
    assert!(done2.parameters.id.is_empty());

    let captured = logs.lock().unwrap();
    assert!(captured
        .iter()
        .any(|l| l == "rouge-apple-biometrics: enroll uid=1000 status=leftover"));
    for line in captured.iter() {
        assert!(!line.contains(secret_label), "log leaked label: {line}");
        assert!(
            !line.contains("00000000000000000000000000000002"),
            "log leaked ID: {line}"
        );
    }
}

#[test]
fn e2e_stale_cancel_flag_does_not_cancel_new_capture_and_unsupported_verify_account_is_internal() {
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_cb = Arc::clone(&logs);
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::with_logger(
        mock.clone(),
        Arc::new(move |line| {
            logs_cb.lock().unwrap().push(line.to_string());
        }),
    ));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    let stale_flag = Arc::new(AtomicBool::new(false));
    let at_commit = Arc::new(Barrier::new(2));
    let allow_commit = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&at_commit);
    let b2 = Arc::clone(&allow_commit);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));

    let s = Arc::clone(&svc);
    let call_thread = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });
    at_commit.wait();
    svc.request_cancel(&stale_flag);
    allow_commit.wait();

    let frames = call_thread.join().unwrap();
    svc.set_before_commit_hook(None);
    let done: VerifyDoneReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(done.parameters.status, "matched");

    // Unsupported INFO_VERIFY_ACCOUNT returns Internal (never NotAllowed) + clear log line.
    mock.set_verify_account_unsupported(true);
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Internal");
    assert!(logs.lock().unwrap().iter().any(|l| {
        l == "rouge-apple-biometrics: verify refused: per-account verification unsupported by kernel"
    }));
}

#[test]
fn e2e_enroll_timeout_and_syscalls_under_unit_filter() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    mock.push_enroll_outcome(MockEnrollOutcome::Timeout);
    let frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Slow"},"more":true}"#,
    );
    assert_eq!(frames.len(), 1);
    let done: EnrollDoneReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(done.parameters.status, "timeout");
    assert_eq!(mock.enroll_start_calls(), 1);

    let (rx, tx) = create_nonblocking_pipe().expect("pipe2 must succeed under unit seccomp filter");
    signal_pipe(std::os::fd::AsRawFd::as_raw_fd(&tx));
    let mut pfd = libc::pollfd {
        fd: std::os::fd::AsRawFd::as_raw_fd(&rx),
        events: libc::POLLIN,
        revents: 0,
    };
    let rc = unsafe { libc::poll(&mut pfd, 1, 100) };
    assert_eq!(rc, 1);
    assert_ne!(pfd.revents & libc::POLLIN, 0);

    let rnd = read_random_bytes::<32>().expect("getrandom must succeed under unit seccomp filter");
    assert!(rnd.iter().any(|&b| b != 0));
    assert!(clock_boottime_ns() > 0);
    assert!(clock_monotonic_ns() > 0);
}

#[test]
fn unit_and_udev_files_match_approved_hardening_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let svc_unit = std::fs::read_to_string(
        root.join("os/files/variants/apple/systemd/rouge-apple-biometrics.service"),
    )
    .unwrap();
    let sock_unit = std::fs::read_to_string(
        root.join("os/files/variants/apple/systemd/rouge-apple-biometrics.socket"),
    )
    .unwrap();
    let udev = std::fs::read_to_string(
        root.join("os/files/variants/apple/udev/70-rouge-apple.rules"),
    )
    .unwrap();

    for required in [
        "User=rouge-apple-biometrics",
        "Group=rouge-apple-biometrics",
        "CapabilityBoundingSet=",
        "AmbientCapabilities=",
        "ProcSubset=pid",
        "SystemCallFilter=@system-service",
        "SystemCallFilter=~@privileged @resources",
        "DevicePolicy=closed",
        "DeviceAllow=/dev/sep-bio rw",
        "Requires=rouge-apple-biometrics.socket",
        "Wants=dbus.socket",
        "After=rouge-apple-fwextract.service rouge-apple-biometrics.socket dbus.socket",
        "Conflicts=sleep.target",
        "Before=sleep.target",
        "up to 21 threads",
        "TasksMax=24",
        "MemoryMax=64M",
        "TimeoutStopSec=12s",
        "LimitCORE=0",
    ] {
        assert!(
            svc_unit.contains(required),
            "rouge-apple-biometrics.service missing required line: {required}"
        );
    }
    for forbidden in ["~@ipc", " @ipc", "sep-bio-rearm", "dev-sep"] {
        assert!(
            !svc_unit.contains(forbidden),
            "rouge-apple-biometrics.service must not contain: {forbidden}"
        );
    }
    assert!(
        !svc_unit.lines().any(|l| l.trim() == "ProtectProc=invisible"),
        "ProtectProc=invisible breaks rouge-peer /proc/PID/cgroup reads"
    );

    for required in [
        "ListenStream=/run/rouge-apple-biometrics/socket",
        "Accept=no",
        "DirectoryMode=0755",
        "SocketMode=0600",
        "WantedBy=sockets.target",
    ] {
        assert!(
            sock_unit.contains(required),
            "rouge-apple-biometrics.socket missing required line: {required}"
        );
    }

    let bio_line = udev
        .lines()
        .find(|l| l.contains(r#"KERNEL=="sep-bio""#))
        .expect("sep-bio udev rule missing");
    assert!(bio_line.contains(r#"GROUP:="rouge-apple-biometrics""#));
    assert!(bio_line.contains(r#"MODE:="0660""#));
    assert!(!bio_line.contains("TAG+="));

    let rearm_line = udev
        .lines()
        .find(|l| l.contains(r#"KERNEL=="sep-bio-rearm""#))
        .expect("sep-bio-rearm udev rule missing");
    assert!(rearm_line.contains(r#"GROUP:="root""#));
    assert!(rearm_line.contains(r#"MODE:="0600""#));
    assert!(!rearm_line.contains("rouge-apple-biometrics"));
    assert!(!rearm_line.contains("TAG+="));
}

// ============================================================================
// Fail-Closed Lid Guard Tests (mock logind over D-Bus)
// ============================================================================

struct MockLogindBusState {
    owner: Option<String>,
    lid_closed: Option<bool>,
}

enum MockBusCmd {
    EmitOwner { sender: String, old: String, new: String },
    EmitLid { sender: String, closed: bool },
    Disconnect,
}

struct MockLogindHarness {
    bus_state: Arc<Mutex<MockLogindBusState>>,
    cmd_tx: tokio::sync::mpsc::UnboundedSender<MockBusCmd>,
    shut_tx: tokio::sync::watch::Sender<bool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl MockLogindHarness {
    fn start(svc: Arc<Service>, initial_owner: Option<&str>, initial_lid_closed: Option<bool>) -> Self {
        let bus_state = Arc::new(Mutex::new(MockLogindBusState {
            owner: initial_owner.map(ToString::to_string),
            lid_closed: initial_lid_closed,
        }));
        let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<MockBusCmd>();
        let (shut_tx, shut_rx) = tokio::sync::watch::channel(false);
        let (refresh_tx, refresh_rx) =
            tokio::sync::mpsc::channel::<std::sync::mpsc::SyncSender<LidState>>(8);
        let (init_tx, init_rx) = std::sync::mpsc::sync_channel::<LidState>(1);

        let rtx = refresh_tx.clone();
        svc.set_lid_refresher(Some(Arc::new(move || {
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            if rtx.try_send(tx).is_err() {
                return LidState::Unknown;
            }
            rx.recv_timeout(CALL_TIMEOUT).unwrap_or(LidState::Unknown)
        })));

        let st_bg = Arc::clone(&bus_state);
        let svc_bg = Arc::clone(&svc);
        let thread = thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .enable_time()
                .build()
                .unwrap();
            rt.block_on(async move {
                use futures_lite::StreamExt;
                use std::collections::HashMap;
                use zbus::message::Type as MessageType;
                use zbus::zvariant::Value;
                use zbus::MessageStream;

                let (client_sock, server_sock) = tokio::net::UnixStream::pair().unwrap();
                let server_fut = zbus::connection::Builder::unix_stream(server_sock)
                    .server(zbus::Guid::generate())
                    .unwrap()
                    .p2p()
                    .build();
                let client_fut = zbus::connection::Builder::unix_stream(client_sock)
                    .p2p()
                    .build();
                let (server, client) = tokio::join!(server_fut, client_fut);
                let (server, client) = (server.unwrap(), client.unwrap());

                let mut srv_shut = shut_rx.clone();
                let srv_task = tokio::spawn(async move {
                    let mut incoming = MessageStream::from(&server);
                    loop {
                        tokio::select! {
                            _ = srv_shut.changed() => break,
                            maybe_msg = incoming.next() => {
                                let Some(Ok(msg)) = maybe_msg else { break };
                                if msg.message_type() != MessageType::MethodCall {
                                    continue;
                                }
                                let header = msg.header();
                                let member = header.member().map(|m| m.as_str()).unwrap_or("");
                                match member {
                                    "AddMatch" => {
                                        let _ = server.reply(&header, &()).await;
                                    }
                                    "GetNameOwner" => {
                                        let owner = st_bg.lock().unwrap().owner.clone();
                                        match owner {
                                            Some(o) => {
                                                let _ = server.reply(&header, &o).await;
                                            }
                                            None => {
                                                let _ = server
                                                    .reply_error(
                                                        &header,
                                                        "org.freedesktop.DBus.Error.NameHasNoOwner",
                                                        &"no owner",
                                                    )
                                                    .await;
                                            }
                                        }
                                    }
                                    "Get" => {
                                        let closed = st_bg.lock().unwrap().lid_closed;
                                        match closed {
                                            Some(b) => {
                                                let val = Value::Bool(b);
                                                let _ = server.reply(&header, &val).await;
                                            }
                                            None => {
                                                let _ = server
                                                    .reply_error(
                                                        &header,
                                                        "org.freedesktop.DBus.Error.Failed",
                                                        &"unavailable",
                                                    )
                                                    .await;
                                            }
                                        }
                                    }
                                    _ => {
                                        let _ = server
                                            .reply_error(
                                                &header,
                                                "org.freedesktop.DBus.Error.UnknownMethod",
                                                &member,
                                            )
                                            .await;
                                    }
                                }
                            }
                            maybe_cmd = cmd_rx.recv() => {
                                match maybe_cmd {
                                    None | Some(MockBusCmd::Disconnect) => break,
                                    Some(MockBusCmd::EmitOwner { sender, old, new }) => {
                                        let msg = zbus::Message::signal(
                                            "/org/freedesktop/DBus",
                                            "org.freedesktop.DBus",
                                            "NameOwnerChanged",
                                        )
                                        .unwrap()
                                        .sender(sender.as_str())
                                        .unwrap()
                                        .build(&("org.freedesktop.login1", old, new))
                                        .unwrap();
                                        let _ = server.send(&msg).await;
                                    }
                                    Some(MockBusCmd::EmitLid { sender, closed }) => {
                                        let mut map: HashMap<&str, Value<'_>> = HashMap::new();
                                        map.insert("LidClosed", Value::Bool(closed));
                                        let empty: Vec<&str> = Vec::new();
                                        let msg = zbus::Message::signal(
                                            "/org/freedesktop/login1",
                                            "org.freedesktop.DBus.Properties",
                                            "PropertiesChanged",
                                        )
                                        .unwrap()
                                        .sender(sender.as_str())
                                        .unwrap()
                                        .build(&("org.freedesktop.login1.Manager", map, empty))
                                        .unwrap();
                                        let _ = server.send(&msg).await;
                                    }
                                }
                            }
                        }
                    }
                    drop(incoming);
                    let _ = server.close().await;
                });

                let _ = run_lid_watcher_with_conn(
                    client,
                    move |state| svc_bg.set_lid_state(state),
                    refresh_rx,
                    shut_rx,
                    Some(init_tx),
                    &|_| {},
                )
                .await;
                let _ = srv_task.await;
            });
        });

        let _ = init_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        Self {
            bus_state,
            cmd_tx,
            shut_tx,
            thread: Some(thread),
        }
    }

    fn set_owner_and_lid(&self, owner: Option<&str>, lid_closed: Option<bool>) {
        let mut g = self.bus_state.lock().unwrap();
        g.owner = owner.map(ToString::to_string);
        g.lid_closed = lid_closed;
    }

    fn emit_owner(&self, sender: &str, old: &str, new: &str) {
        let _ = self.cmd_tx.send(MockBusCmd::EmitOwner {
            sender: sender.to_string(),
            old: old.to_string(),
            new: new.to_string(),
        });
    }

    fn emit_lid(&self, sender: &str, closed: bool) {
        let _ = self.cmd_tx.send(MockBusCmd::EmitLid {
            sender: sender.to_string(),
            closed,
        });
    }

    fn disconnect(&self) {
        let _ = self.cmd_tx.send(MockBusCmd::Disconnect);
    }
}

impl Drop for MockLogindHarness {
    fn drop(&mut self) {
        let _ = self.shut_tx.send(true);
        let _ = self.cmd_tx.send(MockBusCmd::Disconnect);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

fn wait_lid_state(svc: &Service, want: LidState) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if svc.lid_state() == want {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("timed out waiting for lid state {want:?}, got {:?}", svc.lid_state());
}

#[test]
fn e2e_lid_unknown_and_closed_refuse_verify_and_enroll_while_status_list_delete_work() {
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_cb = Arc::clone(&logs);
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::with_logger(
        mock.clone(),
        Arc::new(move |line| {
            logs_cb.lock().unwrap().push(line.to_string());
        }),
    ));

    // 1. Fresh service starts fail-closed (LidState::Unknown): Verify & Enroll
    //    are refused with Unavailable WITHOUT touching the sensor, while Status works.
    assert_eq!(svc.lid_state(), LidState::Unknown);
    let raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");

    let secret_label = "LidClosedSecretLabel";
    let raw = call_once(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Enroll","parameters":{{"uid":1000,"label":"{secret_label}"}},"more":true}}"#
        ),
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(mock.verify_start_calls(), 0);
    assert_eq!(mock.enroll_start_calls(), 0);

    let st_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let st: StatusReply = serde_json::from_slice(&st_raw).unwrap();
    assert!(st.parameters.sensor_present);

    // 2. Absent system bus socket stays Unknown immediately with zero busy-spin.
    let missing_sock = std::env::temp_dir().join(format!(
        "rouge-bio-no-bus-{}/system_bus_socket",
        std::process::id()
    ));
    let svc_nobus = Arc::clone(&svc);
    let nobus_handle = spawn_socket_lid_watcher(
        &missing_sock,
        move |s| svc_nobus.set_lid_state(s),
        |_| {},
    )
    .unwrap();
    assert_eq!(
        nobus_handle.wait_initial(Duration::from_secs(2)),
        LidState::Unknown
    );
    nobus_handle.shutdown_and_join();

    // 3. Connect mock logind with LidClosed = false -> Enroll and Verify succeed.
    let harness = MockLogindHarness::start(Arc::clone(&svc), Some(":1.10"), Some(false));
    wait_lid_state(&svc, LidState::Open);

    let e1 = call_stream(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Enroll","parameters":{{"uid":1000,"label":"{secret_label}"}},"more":true}}"#
        ),
    );
    let done1: EnrollDoneReply = serde_json::from_slice(e1.last().unwrap()).unwrap();
    assert_eq!(done1.parameters.status, "completed");
    let id1 = done1.parameters.id;

    let e2 = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Thumb"},"more":true}"#,
    );
    let done2: EnrollDoneReply = serde_json::from_slice(e2.last().unwrap()).unwrap();
    assert_eq!(done2.parameters.status, "completed");

    mock.push_verify_outcome(MockVerifyOutcome::Match(Some(id1.clone())));
    let v_open = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let v_done: VerifyDoneReply = serde_json::from_slice(v_open.last().unwrap()).unwrap();
    assert_eq!(v_done.parameters.status, "matched");

    // 4. Lid closes -> Verify & Enroll refused with Unavailable (zero sensor calls),
    //    while Status, ListEnrolled, Delete, and DeleteAll ALL keep working!
    let verify_before = mock.verify_start_calls();
    let enroll_before = mock.enroll_start_calls();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    wait_lid_state(&svc, LidState::Closed);

    let v_closed = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&v_closed).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");

    let e_closed = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Blocked"},"more":true}"#,
        true,
    );
    let err: ErrorReply = serde_json::from_slice(&e_closed).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(mock.verify_start_calls(), verify_before);
    assert_eq!(mock.enroll_start_calls(), enroll_before);

    // Status, ListEnrolled, Delete, DeleteAll all continue working while closed!
    let st_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let st: StatusReply = serde_json::from_slice(&st_raw).unwrap();
    assert!(st.parameters.sensor_present);
    assert_eq!(st.parameters.enrolled_count, 2);

    let list_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert_eq!(list.parameters.fingerprints.len(), 2);

    let del_raw = call_once(
        &svc,
        &format!(
            r#"{{"method":"com.rougeos.Biometrics.Delete","parameters":{{"uid":1000,"id":"{id1}"}}}}"#
        ),
        true,
    );
    let _: EmptyReply = serde_json::from_slice(&del_raw).unwrap();

    let del_all_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":1000}}"#,
        true,
    );
    let del_all: DeleteAllReply = serde_json::from_slice(&del_all_raw).unwrap();
    assert_eq!(del_all.parameters.deleted, 1);

    // Log hygiene: refusal logs carry numeric uid and status only, never label or ID.
    let captured = logs.lock().unwrap();
    for line in captured.iter() {
        assert!(!line.contains(secret_label), "log leaked label: {line}");
        assert!(!line.contains(&id1), "log leaked ID: {line}");
    }
    assert!(captured
        .iter()
        .any(|l| l.contains("uid=1000") && l.contains("status=lid_unknown")));
    assert!(captured
        .iter()
        .any(|l| l.contains("uid=1000") && l.contains("status=lid_closed")));
}

#[test]
fn e2e_lid_name_owner_changed_reconnect_spoof_rejection_and_bus_disconnect() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));

    // Pre-enroll a print before connecting the mock bus with logind absent.
    svc.set_open_lid_for_test();
    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // Start with org.freedesktop.login1 absent -> fails closed to Unknown!
    let harness = MockLogindHarness::start(Arc::clone(&svc), None, None);
    wait_lid_state(&svc, LidState::Unknown);

    let err: ErrorReply = serde_json::from_slice(&call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    ))
    .unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");

    // Spoofed PropertiesChanged & spoofed NameOwnerChanged while absent -> ignored!
    harness.emit_lid(":1.99", false);
    harness.emit_owner(":1.99", "", ":1.99");
    thread::sleep(Duration::from_millis(50));
    assert_eq!(svc.lid_state(), LidState::Unknown);

    // Legit logind appears (:1.10, LidClosed = false) -> Verify allowed!
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_owner("org.freedesktop.DBus", "", ":1.10");
    wait_lid_state(&svc, LidState::Open);

    // Spoofed PropertiesChanged(LidClosed = true) from :1.99 -> ignored!
    harness.emit_lid(":1.99", true);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(svc.lid_state(), LidState::Open);

    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let v_ok = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let done: VerifyDoneReply = serde_json::from_slice(&v_ok[0]).unwrap();
    assert_eq!(done.parameters.status, "matched");

    // Legit PropertiesChanged(LidClosed = true) from :1.10 -> Closed!
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    wait_lid_state(&svc, LidState::Closed);

    // Spoofed PropertiesChanged(LidClosed = false) from :1.99 -> ignored, STILL Closed!
    harness.emit_lid(":1.99", false);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(svc.lid_state(), LidState::Closed);
    let err: ErrorReply = serde_json::from_slice(&call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    ))
    .unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");

    // logind loses ownership (:1.10 -> "") -> fails closed to Unknown!
    harness.set_owner_and_lid(None, None);
    harness.emit_owner("org.freedesktop.DBus", ":1.10", "");
    wait_lid_state(&svc, LidState::Unknown);

    // Stale old owner :1.10 emitting LidClosed=false -> ignored!
    harness.emit_lid(":1.10", false);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(svc.lid_state(), LidState::Unknown);

    // New logind owner (:1.11, LidClosed = false) appears -> re-reads & allows Verify!
    harness.set_owner_and_lid(Some(":1.11"), Some(false));
    harness.emit_owner("org.freedesktop.DBus", "", ":1.11");
    wait_lid_state(&svc, LidState::Open);

    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let v_ok2 = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let done2: VerifyDoneReply = serde_json::from_slice(&v_ok2[0]).unwrap();
    assert_eq!(done2.parameters.status, "matched");

    // System bus disconnects -> immediately fails closed to Unknown!
    harness.disconnect();
    wait_lid_state(&svc, LidState::Unknown);
    let err: ErrorReply = serde_json::from_slice(&call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        true,
    ))
    .unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
}

#[test]
fn e2e_lid_close_mid_capture_aborts_active_verify_and_enroll_immediately() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    let harness = MockLogindHarness::start(Arc::clone(&svc), Some(":1.10"), Some(false));
    wait_lid_state(&svc, LidState::Open);

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // 1. Mid-capture lid close aborts active Verify immediately via cancel pipe.
    mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
    let s1 = Arc::clone(&svc);
    let v_thread = thread::spawn(move || {
        call_stream(
            &s1,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });

    // Wait until capture is actively running on the sensor.
    let deadline = Instant::now() + Duration::from_secs(2);
    while svc.active_cancel_flag().is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(svc.active_cancel_flag().is_some());

    let t0 = Instant::now();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    let v_frames = v_thread.join().unwrap();
    assert!(
        t0.elapsed() < Duration::from_millis(800),
        "mid-capture lid close must abort Verify promptly, took {:?}",
        t0.elapsed()
    );
    let err: ErrorReply = serde_json::from_slice(v_frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert!(mock.cancel_calls() >= 1);
    assert!(svc.wait_idle(Duration::from_secs(1)));

    // 2. Reopen lid -> mid-capture lid close aborts active Enroll immediately.
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_lid(":1.10", false);
    wait_lid_state(&svc, LidState::Open);

    let cancels_before = mock.cancel_calls();
    mock.push_enroll_outcome(MockEnrollOutcome::SlowWaitMs(10_000));
    let s2 = Arc::clone(&svc);
    let e_thread = thread::spawn(move || {
        call_stream(
            &s2,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Thumb"},"more":true}"#,
        )
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    while svc.active_cancel_flag().is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(svc.active_cancel_flag().is_some());

    let t1 = Instant::now();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    let e_frames = e_thread.join().unwrap();
    assert!(
        t1.elapsed() < Duration::from_millis(800),
        "mid-capture lid close must abort Enroll promptly, took {:?}",
        t1.elapsed()
    );
    let err: ErrorReply = serde_json::from_slice(e_frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert!(mock.cancel_calls() > cancels_before);
    assert!(svc.wait_idle(Duration::from_secs(1)));

    // Verify no leftover print was left from the aborted Enroll.
    let list_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert_eq!(list.parameters.fingerprints.len(), 1);

    // 3. Reopen lid -> logind disappears mid-capture -> aborts active Verify fail-closed!
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_lid(":1.10", false);
    wait_lid_state(&svc, LidState::Open);

    mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
    let s3 = Arc::clone(&svc);
    let v_thread2 = thread::spawn(move || {
        call_stream(
            &s3,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    while svc.active_cancel_flag().is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    let t2 = Instant::now();
    harness.set_owner_and_lid(None, None);
    harness.emit_owner("org.freedesktop.DBus", ":1.10", "");
    let v_frames2 = v_thread2.join().unwrap();
    assert!(t2.elapsed() < Duration::from_millis(800));
    let err: ErrorReply = serde_json::from_slice(v_frames2.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
}

#[test]
fn e2e_lid_simultaneous_match_or_enroll_done_and_lid_close_never_reports_match() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    let harness = MockLogindHarness::start(Arc::clone(&svc), Some(":1.10"), Some(false));
    wait_lid_state(&svc, LidState::Open);

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // (a) Signal-driven lid close right before commit point after Verify match
    //     MUST refuse with Unavailable and NEVER report "matched"!
    let at_commit = Arc::new(Barrier::new(2));
    let allow_commit = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&at_commit);
    let b2 = Arc::clone(&allow_commit);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let cancels_before = mock.cancel_calls();

    let s = Arc::clone(&svc);
    let t = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
        )
    });
    at_commit.wait();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    wait_lid_state(&svc, LidState::Closed);
    allow_commit.wait();

    let frames = t.join().unwrap();
    svc.set_before_commit_hook(None);
    assert_eq!(frames.len(), 1);
    let wire = std::str::from_utf8(&frames[0]).unwrap();
    assert!(!wire.contains("\"matched\""), "MUST NEVER return matched: {wire}");
    let err: ErrorReply = serde_json::from_slice(&frames[0]).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(mock.cancel_calls(), cancels_before);

    // (b) Live pre-match Properties.Get re-check: logind silently flips
    //     LidClosed = true WITHOUT emitting PropertiesChanged before match ->
    //     live re-check right before reporting match catches it and refuses!
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_lid(":1.10", false);
    wait_lid_state(&svc, LidState::Open);

    // Flip LidClosed = true on the mock bus WITHOUT emitting a signal!
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let frames_live = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    assert_eq!(frames_live.len(), 1);
    let wire_live = std::str::from_utf8(&frames_live[0]).unwrap();
    assert!(
        !wire_live.contains("\"matched\""),
        "live pre-match re-check MUST NEVER return matched: {wire_live}"
    );
    let err_live: ErrorReply = serde_json::from_slice(&frames_live[0]).unwrap();
    assert_eq!(err_live.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(svc.lid_state(), LidState::Closed);

    // (c) Simultaneous Enroll completion + lid close right before commit ->
    //     cleans up the newly enrolled print and returns Unavailable!
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_lid(":1.10", false);
    wait_lid_state(&svc, LidState::Open);

    let at_c2 = Arc::new(Barrier::new(2));
    let allow_c2 = Arc::new(Barrier::new(2));
    let c1 = Arc::clone(&at_c2);
    let c2 = Arc::clone(&allow_c2);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        c1.wait();
        c2.wait();
    })));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);

    let s2 = Arc::clone(&svc);
    let t2 = thread::spawn(move || {
        call_stream(
            &s2,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"LidRaceEnroll"},"more":true}"#,
        )
    });
    at_c2.wait();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    wait_lid_state(&svc, LidState::Closed);
    allow_c2.wait();

    let e_frames = t2.join().unwrap();
    svc.set_before_commit_hook(None);
    let err_e: ErrorReply = serde_json::from_slice(e_frames.last().unwrap()).unwrap();
    assert_eq!(err_e.error, "com.rougeos.Biometrics.Unavailable");

    let list_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert_eq!(
        list.parameters.fingerprints.len(),
        1,
        "aborted lid-close enroll must leave zero leftover prints"
    );

    // (d) Same race when cleanup fails with EBUSY -> honestly reports status=leftover!
    harness.set_owner_and_lid(Some(":1.10"), Some(false));
    harness.emit_lid(":1.10", false);
    wait_lid_state(&svc, LidState::Open);

    let at_c3 = Arc::new(Barrier::new(2));
    let allow_c3 = Arc::new(Barrier::new(2));
    let d1 = Arc::clone(&at_c3);
    let d2 = Arc::clone(&allow_c3);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        d1.wait();
        d2.wait();
    })));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);
    mock.fail_next_cleanup(BackendError::Busy);

    let s3 = Arc::clone(&svc);
    let t3 = thread::spawn(move || {
        call_stream(
            &s3,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"LidLeftover"},"more":true}"#,
        )
    });
    at_c3.wait();
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    harness.emit_lid(":1.10", true);
    wait_lid_state(&svc, LidState::Closed);
    allow_c3.wait();

    let e_frames2 = t3.join().unwrap();
    svc.set_before_commit_hook(None);
    let done_left: EnrollDoneReply = serde_json::from_slice(e_frames2.last().unwrap()).unwrap();
    assert_eq!(done_left.parameters.status, "leftover");
}

#[cfg(target_os = "linux")]
#[test]
fn e2e_lid_live_private_dbus_broker_if_available() {
    if !std::path::Path::new("/usr/sbin/dbus-broker-launch").exists() {
        return;
    }

    let dir = std::env::temp_dir().join(format!("rouge-bio-dbus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sock = dir.join("bus");
    let cfg = dir.join("bus.conf");
    std::fs::write(
        &cfg,
        format!(
            r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-BUS Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:path={}</listen>
  <policy context="default">
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
    <allow own="*"/>
  </policy>
</busconfig>
"#,
            sock.display()
        ),
    )
    .unwrap();

    let py = r#"
import os, signal, socket, subprocess, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.bind(sys.argv[1])
s.listen(32)
if s.fileno() != 3:
    os.dup2(s.fileno(), 3)
os.set_inheritable(3, True)
def pre():
    os.environ["LISTEN_PID"] = str(os.getpid())
    os.environ["LISTEN_FDS"] = "1"
p = subprocess.Popen(
    ["/usr/sbin/dbus-broker-launch", "--scope", "user", "--config-file", sys.argv[2]],
    pass_fds=(3,),
    preexec_fn=pre,
)
def stop(*_):
    p.terminate()
    try:
        p.wait(timeout=2)
    except Exception:
        p.kill()
    sys.exit(0)
signal.signal(signal.SIGTERM, stop)
signal.signal(signal.SIGINT, stop)
p.wait()
"#;
    let mut broker = std::process::Command::new("python3")
        .args(["-c", py, sock.to_str().unwrap(), cfg.to_str().unwrap()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn private dbus-broker-launch");

    let ready_deadline = Instant::now() + Duration::from_secs(3);
    while !sock.exists() && Instant::now() < ready_deadline {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(sock.exists(), "private dbus-broker socket never appeared");

    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    let lid_svc = Arc::clone(&svc);
    let lid_handle = spawn_socket_lid_watcher(
        &sock,
        move |st| lid_svc.set_lid_state(st),
        |_| {},
    )
    .unwrap();
    // org.freedesktop.login1 is absent at startup -> Unknown (fail-closed).
    assert_eq!(lid_handle.wait_initial(Duration::from_secs(3)), LidState::Unknown);
    svc.attach_lid_watcher(lid_handle);

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .unwrap();
    let addr = format!("unix:path={}", sock.display());

    rt.block_on(async {
        use std::collections::HashMap;
        use std::sync::atomic::Ordering;

        async fn wait_lid_state_async(svc: &Service, want: LidState) {
            let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
            while tokio::time::Instant::now() < deadline {
                if svc.lid_state() == want {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            panic!(
                "timed out waiting for lid state {want:?}, got {:?}",
                svc.lid_state()
            );
        }

        struct MockMgr {
            closed: Arc<AtomicBool>,
        }
        #[zbus::interface(name = "org.freedesktop.login1.Manager")]
        impl MockMgr {
            #[zbus(property)]
            fn lid_closed(&self) -> bool {
                self.closed.load(Ordering::SeqCst)
            }
        }

        let closed1 = Arc::new(AtomicBool::new(false));
        let owner1 = zbus::connection::Builder::address(addr.as_str())
            .unwrap()
            .name("org.freedesktop.login1")
            .unwrap()
            .serve_at(
                "/org/freedesktop/login1",
                MockMgr {
                    closed: Arc::clone(&closed1),
                },
            )
            .unwrap()
            .build()
            .await
            .unwrap();

        wait_lid_state_async(&svc, LidState::Open).await;

        // Broadcast AND unicast spoofs from another peer on the real dbus-broker MUST be ignored.
        let spoofer = zbus::connection::Builder::address(addr.as_str())
            .unwrap()
            .build()
            .await
            .unwrap();
        let list_reply = spoofer
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "ListNames",
                &(),
            )
            .await
            .unwrap();
        let names: Vec<String> = list_reply.body().deserialize().unwrap();
        let mut spoof_targets: Vec<Option<String>> = vec![None];
        for n in names {
            if n.starts_with(':')
                && Some(n.as_str()) != spoofer.unique_name().map(|u| u.as_str())
                && Some(n.as_str()) != owner1.unique_name().map(|u| u.as_str())
            {
                spoof_targets.push(Some(n));
            }
        }
        assert!(
            spoof_targets.len() >= 2,
            "expected watcher unique bus name for unicast spoof check"
        );
        let empty: Vec<&str> = Vec::new();
        for dest in &spoof_targets {
            let mut spoof_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
            spoof_map.insert("LidClosed", zbus::zvariant::Value::Bool(true));
            spoofer
                .emit_signal(
                    dest.as_deref(),
                    "/org/freedesktop/login1",
                    "org.freedesktop.DBus.Properties",
                    "PropertiesChanged",
                    &("org.freedesktop.login1.Manager", spoof_map, &empty),
                )
                .await
                .unwrap();
        }
        tokio::time::sleep(Duration::from_millis(80)).await;
        assert_eq!(svc.lid_state(), LidState::Open);

        // Enroll and Verify succeed while lid is open on the live broker.
        // Run blocking Varlink calls off the current_thread tokio runtime so
        // MockMgr can answer the live pre-commit Properties.Get re-check.
        let svc_e = Arc::clone(&svc);
        let e_frames = tokio::task::spawn_blocking(move || {
            call_stream(
                &svc_e,
                r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Broker"},"more":true}"#,
            )
        })
        .await
        .unwrap();
        let e_done: EnrollDoneReply = serde_json::from_slice(e_frames.last().unwrap()).unwrap();
        assert_eq!(e_done.parameters.status, "completed");

        mock.push_verify_outcome(MockVerifyOutcome::Match(None));
        let svc_v = Arc::clone(&svc);
        let v_frames = tokio::task::spawn_blocking(move || {
            call_stream(
                &svc_v,
                r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
            )
        })
        .await
        .unwrap();
        let v_done: VerifyDoneReply = serde_json::from_slice(v_frames.last().unwrap()).unwrap();
        assert_eq!(v_done.parameters.status, "matched");

        // Legit owner emits LidClosed = true -> Closed! Verify is refused.
        closed1.store(true, Ordering::SeqCst);
        let mut real_map: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
        real_map.insert("LidClosed", zbus::zvariant::Value::Bool(true));
        owner1
            .emit_signal(
                Option::<&str>::None,
                "/org/freedesktop/login1",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &("org.freedesktop.login1.Manager", real_map, &empty),
            )
            .await
            .unwrap();
        wait_lid_state_async(&svc, LidState::Closed).await;
        let v_refused = call_once(
            &svc,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
            true,
        );
        let err: ErrorReply = serde_json::from_slice(&v_refused).unwrap();
        assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");

        // Owner1 exits (logind restart) -> Unknown, then Owner2 appears open -> Open!
        drop(owner1);
        wait_lid_state_async(&svc, LidState::Unknown).await;

        let closed2 = Arc::new(AtomicBool::new(false));
        let owner2 = zbus::connection::Builder::address(addr.as_str())
            .unwrap()
            .name("org.freedesktop.login1")
            .unwrap()
            .serve_at(
                "/org/freedesktop/login1",
                MockMgr {
                    closed: Arc::clone(&closed2),
                },
            )
            .unwrap()
            .build()
            .await
            .unwrap();
        wait_lid_state_async(&svc, LidState::Open).await;

        drop(spoofer);
        drop(owner2);
    });

    drop(svc);
    let _ = broker.kill();
    let _ = broker.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_cleanup_aborted_enroll_does_not_hold_capture_state_lock() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_lid_state(LidState::Open);
    svc.set_lid_refresher(Some(Arc::new(|| LidState::Open)));

    let in_cleanup = Arc::new(Barrier::new(2));
    let release_cleanup = Arc::new(Barrier::new(2));
    let c1 = Arc::clone(&in_cleanup);
    let c2 = Arc::clone(&release_cleanup);
    mock.set_cleanup_hook(Some(Arc::new(move || {
        c1.wait();
        c2.wait();
    })));

    // Trigger aborted enroll cleanup via lid close right before commit.
    let at_commit = Arc::new(Barrier::new(2));
    let allow_commit = Arc::new(Barrier::new(2));
    let b1 = Arc::clone(&at_commit);
    let b2 = Arc::clone(&allow_commit);
    svc.set_before_commit_hook(Some(Arc::new(move || {
        b1.wait();
        b2.wait();
    })));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);

    let s = Arc::clone(&svc);
    let enroll_thread = thread::spawn(move || {
        call_stream(
            &s,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"CleanupLock"},"more":true}"#,
        )
    });

    at_commit.wait();
    svc.set_lid_state(LidState::Closed);
    allow_commit.wait();

    // Wait until worker is blocked inside backend.cleanup_aborted_enroll().
    in_cleanup.wait();

    // While cleanup_aborted_enroll is blocked, BOTH Status and set_lid_state
    // MUST complete immediately without blocking on Mutex<CaptureState>!
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let s_status = Arc::clone(&svc);
    let probe = thread::spawn(move || {
        let raw = call_once(
            &s_status,
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
            true,
        );
        let st: StatusReply = serde_json::from_slice(&raw).unwrap();
        assert!(st.parameters.busy, "capture slot must remain busy during cleanup");
        s_status.set_lid_state(LidState::Open);
        assert_eq!(s_status.lid_state(), LidState::Open);
        let _ = done_tx.send(());
    });

    let probe_ok = done_rx.recv_timeout(Duration::from_millis(500)).is_ok();
    // Always release cleanup before asserting so the test never hangs on failure.
    release_cleanup.wait();
    let frames = enroll_thread.join().unwrap();
    probe.join().unwrap();
    svc.set_before_commit_hook(None);
    mock.set_cleanup_hook(None);

    assert!(
        probe_ok,
        "Status and set_lid_state blocked while cleanup_aborted_enroll ran (Mutex<CaptureState> held across I/O!)"
    );
    let err: ErrorReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
}

#[test]
fn e2e_enroll_live_lid_recheck_catches_silent_close_and_cleans_up() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    let harness = MockLogindHarness::start(Arc::clone(&svc), Some(":1.10"), Some(false));
    wait_lid_state(&svc, LidState::Open);

    // Flip LidClosed = true on the mock bus WITHOUT emitting PropertiesChanged!
    harness.set_owner_and_lid(Some(":1.10"), Some(true));
    mock.push_enroll_outcome(MockEnrollOutcome::Success);

    let frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"SilentCloseEnroll"},"more":true}"#,
    );
    let last = std::str::from_utf8(frames.last().unwrap()).unwrap();
    assert!(
        !last.contains("\"completed\""),
        "Enroll MUST NEVER commit completed while lid is closed: {last}"
    );
    let err: ErrorReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(svc.lid_state(), LidState::Closed);

    // Aborted enroll print MUST be cleaned up.
    let list_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert!(
        list.parameters.fingerprints.is_empty(),
        "aborted silent-close enroll must leave zero prints"
    );
}

#[test]
fn e2e_fresh_lid_unknown_refuses_current_capture_without_wedging_open_state() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_lid_state(LidState::Open);
    svc.set_lid_refresher(Some(Arc::new(|| LidState::Open)));

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // Simulate a timeout skew where the synchronous refresher returns Unknown
    // without `lid-watch` changing its authoritative Open state.
    svc.set_lid_refresher(Some(Arc::new(|| LidState::Unknown)));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let err: ErrorReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(
        svc.lid_state(),
        LidState::Open,
        "stale fresh_lid=Unknown MUST NOT overwrite lid-watch's authoritative Open state"
    );

    // Once the refresher succeeds again, a subsequent Verify MUST succeed
    // (not remain permanently wedged in Unknown while lid-watch is idle in Open).
    svc.set_lid_refresher(Some(Arc::new(|| LidState::Open)));
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let v2_frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let done: VerifyDoneReply = serde_json::from_slice(v2_frames.last().unwrap()).unwrap();
    assert_eq!(done.parameters.status, "matched");
}

#[test]
fn e2e_missing_lid_refresher_fails_closed_on_verify_and_enroll() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));

    // First enroll a print with an explicit test refresher so we can test Verify too.
    svc.set_open_lid_for_test();
    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Seed"},"more":true}"#,
    );

    // Clear lid_refresher while lid_state is Open -> BOTH Enroll and Verify MUST fail closed,
    // without overwriting lid-watch's authoritative lid_state!
    svc.set_lid_state(LidState::Open);
    svc.set_lid_refresher(None);

    mock.push_enroll_outcome(MockEnrollOutcome::Success);
    let e_frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"NoRefresher"},"more":true}"#,
    );
    let err: ErrorReply = serde_json::from_slice(e_frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(svc.lid_state(), LidState::Open);

    // Aborted enroll print MUST be cleaned up (only "Seed" remains).
    let list_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000}}"#,
        true,
    );
    let list: ListEnrolledReply = serde_json::from_slice(&list_raw).unwrap();
    assert_eq!(list.parameters.fingerprints.len(), 1);

    // Same for Verify with no lid_refresher.
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    let v_frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let v_err: ErrorReply = serde_json::from_slice(v_frames.last().unwrap()).unwrap();
    assert_eq!(v_err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(svc.lid_state(), LidState::Open);
}

#[test]
fn e2e_request_shutdown_followed_by_lid_unknown_cancels_cleanly_not_unavailable() {
    // Case A: shutdown + watcher-teardown Unknown right at the pre-commit decision boundary.
    {
        let mock = Arc::new(MockBiometricsBackend::new());
        let svc = Arc::new(Service::new(mock.clone()));
        svc.set_open_lid_for_test();
        let _ = call_stream(
            &svc,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
        );

        let at_commit = Arc::new(Barrier::new(2));
        let allow_commit = Arc::new(Barrier::new(2));
        let b1 = Arc::clone(&at_commit);
        let b2 = Arc::clone(&allow_commit);
        svc.set_before_commit_hook(Some(Arc::new(move || {
            b1.wait();
            b2.wait();
        })));
        mock.push_verify_outcome(MockVerifyOutcome::Match(None));

        let s = Arc::clone(&svc);
        let call_thread = thread::spawn(move || {
            call_stream(
                &s,
                r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
            )
        });

        at_commit.wait();
        svc.request_shutdown();
        svc.set_lid_state(LidState::Unknown);
        allow_commit.wait();

        let frames = call_thread.join().unwrap();
        svc.set_before_commit_hook(None);
        let last = std::str::from_utf8(frames.last().unwrap()).unwrap();
        assert!(
            !last.contains("Unavailable"),
            "SIGTERM shutdown followed by lid Unknown MUST return cancelled, not Unavailable: {last}"
        );
        let done: VerifyDoneReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
        assert_eq!(done.parameters.status, "cancelled");
    }

    // Case B: shutdown + watcher-teardown Unknown while actively waiting on sensor.
    {
        let mock = Arc::new(MockBiometricsBackend::new());
        let svc = Arc::new(Service::new(mock.clone()));
        svc.set_open_lid_for_test();
        let _ = call_stream(
            &svc,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
        );

        mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(10_000));
        let s = Arc::clone(&svc);
        let call_thread = thread::spawn(move || {
            call_stream(
                &s,
                r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
            )
        });

        thread::sleep(Duration::from_millis(50));
        svc.request_shutdown();
        svc.set_lid_state(LidState::Unknown);
        assert!(svc.wait_idle(Duration::from_secs(2)));

        let frames = call_thread.join().unwrap();
        let done: VerifyDoneReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
        assert_eq!(done.parameters.status, "cancelled");
    }
}

#[test]
fn e2e_verify_clean_ok_skips_redundant_cancel_on_late_lid_close() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    svc.set_open_lid_for_test();

    let _ = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Index"},"more":true}"#,
    );

    // Arm fail_next_cancel(): if Verify already returned Ok(matched), we must
    // NOT call redundant backend.cancel() and must NOT invalidate the fd!
    let cancels_before = mock.cancel_calls();
    let inv_before = mock.invalidate_calls();
    mock.fail_next_cancel();
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    svc.set_lid_refresher(Some(Arc::new(|| LidState::Closed)));

    let frames = call_stream(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
    );
    let err: ErrorReply = serde_json::from_slice(frames.last().unwrap()).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Unavailable");
    assert_eq!(
        mock.cancel_calls(),
        cancels_before,
        "Verify that already returned Ok must skip redundant backend.cancel()"
    );
    assert_eq!(
        mock.invalidate_calls(),
        inv_before,
        "Verify that already returned Ok must not unnecessarily invalidate fd"
    );
}

#[test]
fn e2e_startup_does_not_block_status_while_initial_lid_probe_pending_and_shutdown_interrupts_verify_wait() {
    let dir = std::env::temp_dir().join(format!(
        "rouge-bio-startup-wait-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sock_path = dir.join("bus");

    // Hung D-Bus socket: accepts connection and holds it open so initial lid
    // probe stays in progress.
    let listener = std::os::unix::net::UnixListener::bind(&sock_path).unwrap();
    let accepted = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let stop_srv = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let acc_bg = Arc::clone(&accepted);
    let stop_bg = Arc::clone(&stop_srv);
    let server_thread = thread::spawn(move || {
        let _conn = listener.accept().ok();
        {
            let mut g = acc_bg.0.lock().unwrap();
            *g = true;
            acc_bg.1.notify_all();
        }
        let mut g = stop_bg.0.lock().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !*g && Instant::now() < deadline {
            let (ng, _) = stop_bg
                .1
                .wait_timeout(g, Duration::from_millis(50))
                .unwrap();
            g = ng;
        }
    });

    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));
    let lid_svc = Arc::clone(&svc);
    let handle = spawn_socket_lid_watcher(
        &sock_path,
        move |st| lid_svc.set_lid_state(st),
        |_| {},
    )
    .unwrap();
    svc.attach_lid_watcher(handle);

    // Wait until the watcher actually connected and is blocked in handshake.
    {
        let mut g = accepted.0.lock().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while !*g && Instant::now() < deadline {
            let (ng, _) = accepted
                .1
                .wait_timeout(g, Duration::from_millis(20))
                .unwrap();
            g = ng;
        }
        assert!(*g, "watcher did not connect to hung test socket");
    }

    // 1. Status MUST return immediately without waiting for the 3 s lid probe!
    let t0 = Instant::now();
    let st_raw = call_once(
        &svc,
        r#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#,
        true,
    );
    let st: StatusReply = serde_json::from_slice(&st_raw).unwrap();
    assert!(st.parameters.sensor_present);
    assert!(
        t0.elapsed() < Duration::from_millis(300),
        "Status must not stall behind initial lid probe ({:?})",
        t0.elapsed()
    );

    // 2. Verify waits for the initial lid probe, and request_shutdown() wakes
    //    it immediately!
    let s_v = Arc::clone(&svc);
    let v_thread = thread::spawn(move || {
        call_once(
            &s_v,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#,
            true,
        )
    });
    thread::sleep(Duration::from_millis(40));
    let t1 = Instant::now();
    svc.request_shutdown();
    let v_raw = v_thread.join().unwrap();
    assert!(
        t1.elapsed() < Duration::from_millis(500),
        "request_shutdown must wake Verify waiting on initial lid probe ({:?})",
        t1.elapsed()
    );
    let err: ErrorReply = serde_json::from_slice(&v_raw).unwrap();
    assert_eq!(err.error, "com.rougeos.Biometrics.Internal");

    drop(svc);
    {
        let mut g = stop_srv.0.lock().unwrap();
        *g = true;
        stop_srv.1.notify_all();
    }
    let _ = server_thread.join();
    let _ = std::fs::remove_dir_all(&dir);
}
