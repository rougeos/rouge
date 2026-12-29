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
    mock.fail_next_cancel();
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
    assert!(mock.cancel_calls() >= 1);
    assert!(mock.invalidate_calls() >= 1);
}

#[test]
fn e2e_item2_shutdown_cancels_before_invalidating_fd() {
    let mock = Arc::new(MockBiometricsBackend::new());
    let svc = Arc::new(Service::new(mock.clone()));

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
        "After=rouge-apple-fwextract.service rouge-apple-biometrics.socket",
        "Conflicts=sleep.target",
        "Before=sleep.target",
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
