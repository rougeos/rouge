// SPDX-License-Identifier: MIT
//! End-to-end UNIX-socket D-Bus integration tests for `io.rouge.Biometrics`
//! (compiled only when `--features mock` is enabled).

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rouge_biometrics_apple::auth::{LinuxDbusPeerResolver, MockPeerResolver, PeerIdentity, PeerResolver};
use rouge_biometrics_apple::backend::mock::{
    MockBiometricsBackend, MockEnrollOutcome, MockVerifyOutcome,
};
use rouge_biometrics_apple::biometrics::{
    BIOMETRICS_BUS_NAME, BIOMETRICS_INTERFACE, BIOMETRICS_OBJECT_PATH, ERR_BUSY,
    ERR_CAPACITY_FULL, ERR_INVALID_ARGS, ERR_LOCKOUT, ERR_NOT_FOUND, ERR_NO_ACTION_IN_PROGRESS,
    ERR_NO_SENSOR, ERR_PERMISSION_DENIED, ERR_PROPERTY_READ_ONLY,
};
use rouge_biometrics_apple::daemon::mock_broker::{
    run_self_test, spawn_mock_daemon, MockDbusBroker,
};
use rouge_biometrics_apple::dbus::{
    DbusAddress, DbusConnection, DbusError, DbusValue, DBUS_INTERFACE_INTROSPECTABLE,
    DBUS_INTERFACE_PEER, DBUS_INTERFACE_PROPERTIES,
};

fn unique_sock(tag: &str) -> DbusAddress {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    DbusAddress::UnixPath(PathBuf::from(format!(
        "/tmp/rouge-bio-e2e-{tag}-{}-{nanos}.sock",
        std::process::id()
    )))
}

fn find_dict_entry<'a>(map: &'a [DbusValue], key: &str) -> Option<&'a DbusValue> {
    for item in map {
        if let DbusValue::DictEntry(k, v) = item {
            if k.as_str() == Some(key) {
                if let DbusValue::Variant(inner) = v.as_ref() {
                    return Some(inner.as_ref());
                }
            }
        }
    }
    None
}

#[test]
fn self_test_roundtrip_passes() {
    let rep = run_self_test().expect("self-test failed");
    assert!(rep.checks_passed >= 6);
    assert_eq!(rep.enroll_progress_seen, 4);
}

#[test]
fn authorization_matrix_enforced_over_real_unix_socket() {
    let addr = unique_sock("auth");
    let broker = MockDbusBroker::start(addr.clone()).unwrap();
    let mock = Arc::new(MockBiometricsBackend::new());
    let resolver = Arc::new(MockPeerResolver::new());
    let daemon = spawn_mock_daemon(&addr, Arc::clone(&mock), Arc::clone(&resolver)).unwrap();

    let mut root = DbusConnection::connect_with_uid(&addr, 0).unwrap();
    let mut alice = DbusConnection::connect_with_uid(&addr, 1000).unwrap();
    let mut bob_inactive = DbusConnection::connect_with_uid(&addr, 1001).unwrap();
    let mut flatpak_alice = DbusConnection::connect_with_uid(&addr, 1000).unwrap();

    resolver.insert(PeerIdentity {
        sender: root.unique_name.clone(),
        uid: 0,
        pid: 1,
        is_active_seat0_user: false,
        is_sandboxed: false,
    });
    resolver.insert(PeerIdentity {
        sender: alice.unique_name.clone(),
        uid: 1000,
        pid: 1000,
        is_active_seat0_user: true,
        is_sandboxed: false,
    });
    resolver.insert(PeerIdentity {
        sender: bob_inactive.unique_name.clone(),
        uid: 1001,
        pid: 1001,
        is_active_seat0_user: false,
        is_sandboxed: false,
    });
    resolver.insert(PeerIdentity {
        sender: flatpak_alice.unique_name.clone(),
        uid: 1000,
        pid: 1002,
        is_active_seat0_user: true,
        is_sandboxed: true,
    });

    // Root enrolls one print for Alice (1000) and one for Bob (1001).
    // Assert unicast destination == root.unique_name on EnrollProgress & EnrollDone.
    for (uid, label) in [(1000u32, "Alice Index"), (1001u32, "Bob Thumb")] {
        root.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(uid), DbusValue::String(label.into())],
        )
        .unwrap();
        loop {
            let sig = root.next_signal().unwrap();
            match sig.member.as_deref() {
                Some("EnrollProgress") => {
                    assert_eq!(sig.destination.as_deref(), Some(root.unique_name.as_str()));
                }
                Some("EnrollDone") => {
                    assert_eq!(sig.destination.as_deref(), Some(root.unique_name.as_str()));
                    assert_eq!(sig.body[0].as_str(), Some("completed"));
                    break;
                }
                _ => {}
            }
        }
    }

    // Wait briefly so capture worker finishes cleanup.
    thread::sleep(Duration::from_millis(30));

    // Active Alice (uid=1000) sees ONLY her own enrolled-count == 1 in Status,
    // Properties.Get("EnrolledCount"), and Properties.GetAll even though Bob (uid=1001)
    // also has a print enrolled; root sees the global count == 2.
    let status = alice
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "Status",
            vec![],
        )
        .unwrap();
    let dict = status.body[0].as_array().unwrap();
    assert_eq!(find_dict_entry(dict, "sensor-present").and_then(DbusValue::as_bool), Some(true));
    assert_eq!(find_dict_entry(dict, "enrolled-count").and_then(DbusValue::as_u32), Some(1));

    let alice_prop = alice
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            DBUS_INTERFACE_PROPERTIES,
            "Get",
            vec![
                DbusValue::String(BIOMETRICS_INTERFACE.into()),
                DbusValue::String("EnrolledCount".into()),
            ],
        )
        .unwrap();
    assert_eq!(
        alice_prop.body[0].clone().into_variant_inner().and_then(|v| v.as_u32()),
        Some(1)
    );

    let alice_all = alice
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            DBUS_INTERFACE_PROPERTIES,
            "GetAll",
            vec![DbusValue::String(BIOMETRICS_INTERFACE.into())],
        )
        .unwrap();
    assert_eq!(
        find_dict_entry(alice_all.body[0].as_array().unwrap(), "EnrolledCount")
            .and_then(DbusValue::as_u32),
        Some(1)
    );

    let root_status = root
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "Status",
            vec![],
        )
        .unwrap();
    assert_eq!(
        find_dict_entry(root_status.body[0].as_array().unwrap(), "enrolled-count")
            .and_then(DbusValue::as_u32),
        Some(2)
    );

    // Unicast VerifyResult: Alice verifies her own UID and receives VerifyResult addressed ONLY to her.
    mock.push_verify_outcome(MockVerifyOutcome::Match(None));
    alice
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        )
        .unwrap();
    loop {
        let sig = alice.next_signal().unwrap();
        if sig.member.as_deref() == Some("VerifyResult") {
            assert_eq!(sig.destination.as_deref(), Some(alice.unique_name.as_str()));
            assert_eq!(sig.body[0].as_str(), Some("match"));
            assert_eq!(sig.body[1].as_bool(), Some(true));
            break;
        }
    }
    thread::sleep(Duration::from_millis(20));

    // Root EnrollStart rejects non-human UIDs (0 and 851) with InvalidArgs.
    for bad_uid in [0u32, 851] {
        match root.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![DbusValue::Uint32(bad_uid), DbusValue::String("Bad".into())],
        ) {
            Err(DbusError::RemoteError { ref name, .. }) => {
                assert_eq!(name, ERR_INVALID_ARGS, "EnrollStart({bad_uid})")
            }
            other => panic!("expected InvalidArgs for EnrollStart({bad_uid}), got {other:?}"),
        }
    }

    let alice_prints = alice
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1000)],
        )
        .unwrap();
    let arr = alice_prints.body[0].as_array().unwrap();
    assert_eq!(arr.len(), 1);
    let alice_id = arr[0].as_struct().unwrap()[0].as_str().unwrap().to_string();

    for (member, args) in [
        ("ListEnrolled", vec![DbusValue::Uint32(1001)]),
        ("VerifyStart", vec![DbusValue::Uint32(1001)]),
        (
            "EnrollStart",
            vec![DbusValue::Uint32(1000), DbusValue::String("Sneaky".into())],
        ),
        (
            "Delete",
            vec![DbusValue::Uint32(1000), DbusValue::String(alice_id.clone())],
        ),
        ("DeleteAll", vec![DbusValue::Uint32(1000)]),
    ] {
        match alice.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            member,
            args,
        ) {
            Err(DbusError::RemoteError { ref name, .. }) => {
                assert_eq!(name, ERR_PERMISSION_DENIED, "Alice {member}")
            }
            other => panic!("expected PermissionDenied for Alice {member}, got {other:?}"),
        }
    }

    // Inactive Bob and sandboxed Flatpak Alice are rejected even for Status & own UID.
    for (who, conn, uid) in [
        ("inactive Bob", &mut bob_inactive, 1001u32),
        ("sandboxed Alice", &mut flatpak_alice, 1000u32),
    ] {
        for (member, args) in [
            ("Status", vec![]),
            ("ListEnrolled", vec![DbusValue::Uint32(uid)]),
            ("VerifyStart", vec![DbusValue::Uint32(uid)]),
        ] {
            match conn.call(
                BIOMETRICS_BUS_NAME,
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                member,
                args,
            ) {
                Err(DbusError::RemoteError { ref name, .. }) => {
                    assert_eq!(name, ERR_PERMISSION_DENIED, "{who} {member}")
                }
                other => panic!("expected PermissionDenied for {who} {member}, got {other:?}"),
            }
        }
    }

    // Root DeleteAll(1000) removes Alice's print ONLY; Bob's print remains intact!
    root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "DeleteAll",
        vec![DbusValue::Uint32(1000)],
    )
    .unwrap();
    let alice_after = root
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1000)],
        )
        .unwrap();
    assert!(alice_after.body[0].as_array().unwrap().is_empty());
    let bob_after = root
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "ListEnrolled",
            vec![DbusValue::Uint32(1001)],
        )
        .unwrap();
    assert_eq!(bob_after.body[0].as_array().unwrap().len(), 1);

    drop(flatpak_alice);
    drop(bob_inactive);
    drop(alice);
    drop(root);
    broker.shutdown();
    let _ = daemon.join();
}

#[test]
fn async_cancel_disconnect_lockout_and_capacity_over_unix_socket() {
    let addr = unique_sock("lifecycle");
    let broker = MockDbusBroker::start(addr.clone()).unwrap();
    let mock = Arc::new(MockBiometricsBackend::new());
    mock.set_enroll_stages(3);
    let resolver = Arc::new(MockPeerResolver::with_default_root());
    let daemon = spawn_mock_daemon(&addr, Arc::clone(&mock), Arc::clone(&resolver)).unwrap();

    let mut root = DbusConnection::connect_with_uid(&addr, 0).unwrap();
    let mut watcher = DbusConnection::connect_with_uid(&addr, 0).unwrap();

    // EnrollCancel / VerifyCancel when idle -> NoActionInProgress
    for member in ["EnrollCancel", "VerifyCancel"] {
        match root.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            member,
            vec![],
        ) {
            Err(DbusError::RemoteError { ref name, .. }) => {
                assert_eq!(name, ERR_NO_ACTION_IN_PROGRESS)
            }
            other => panic!("expected NoActionInProgress for {member}, got {other:?}"),
        }
    }

    // Start slow enroll, confirm Status reports busy=true & second EnrollStart returns Busy, then EnrollCancel!
    mock.push_enroll_outcome(MockEnrollOutcome::SlowWaitMs(5000));
    root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "EnrollStart",
        vec![DbusValue::Uint32(1000), DbusValue::String("Slow".into())],
    )
    .unwrap();

    let st = watcher
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "Status",
            vec![],
        )
        .unwrap();
    assert_eq!(
        find_dict_entry(st.body[0].as_array().unwrap(), "busy").and_then(DbusValue::as_bool),
        Some(true)
    );

    match watcher.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "EnrollStart",
        vec![DbusValue::Uint32(1000), DbusValue::String("Dup".into())],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_BUSY),
        other => panic!("expected Busy, got {other:?}"),
    }

    // ListEnrolled also returns Busy while a capture is in flight.
    match watcher.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "ListEnrolled",
        vec![DbusValue::Uint32(1000)],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_BUSY),
        other => panic!("expected Busy for ListEnrolled during capture, got {other:?}"),
    }

    root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "EnrollCancel",
        vec![],
    )
    .unwrap();
    loop {
        let sig = root.next_signal().unwrap();
        if sig.member.as_deref() == Some("EnrollDone") {
            assert_eq!(sig.body[0].as_str(), Some("cancelled"));
            break;
        }
    }
    thread::sleep(Duration::from_millis(30));

    // Fill capacity (3 prints), verify 4th fails with CapacityFull.
    for i in 1..=3 {
        root.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "EnrollStart",
            vec![
                DbusValue::Uint32(1000),
                DbusValue::String(format!("Finger {i}")),
            ],
        )
        .unwrap();
        loop {
            let sig = root.next_signal().unwrap();
            if sig.member.as_deref() == Some("EnrollDone") {
                assert_eq!(sig.body[0].as_str(), Some("completed"));
                break;
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    match root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "EnrollStart",
        vec![DbusValue::Uint32(1000), DbusValue::String("Fourth".into())],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_CAPACITY_FULL),
        other => panic!("expected CapacityFull, got {other:?}"),
    }

    // Verify disconnect auto-cancels in-flight capture (and unicast VerifyResult is
    // never broadcast to other clients like `root`)!
    {
        let mut transient = DbusConnection::connect_with_uid(&addr, 0).unwrap();
        mock.push_verify_outcome(MockVerifyOutcome::SlowWaitMs(5000));
        transient
            .call(
                BIOMETRICS_BUS_NAME,
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                "VerifyStart",
                vec![DbusValue::Uint32(1000)],
            )
            .unwrap();
        // Drop client without calling VerifyCancel -> NameOwnerChanged cancels capture.
        drop(transient);
    }
    let mut cleared = false;
    for _ in 0..50 {
        let st = root
            .call(
                BIOMETRICS_BUS_NAME,
                BIOMETRICS_OBJECT_PATH,
                BIOMETRICS_INTERFACE,
                "Status",
                vec![],
            )
            .unwrap();
        if find_dict_entry(st.body[0].as_array().unwrap(), "busy").and_then(DbusValue::as_bool)
            == Some(false)
        {
            cleared = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(cleared, "disconnect did not auto-cancel active capture");

    // 5 consecutive no-matches trip lockout -> next VerifyStart fails closed with Lockout.
    for attempt in 1..=5 {
        mock.push_verify_outcome(MockVerifyOutcome::NoMatch);
        root.call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "VerifyStart",
            vec![DbusValue::Uint32(1000)],
        )
        .unwrap();
        loop {
            let sig = root.next_signal().unwrap();
            if sig.member.as_deref() == Some("VerifyResult") {
                let expected = if attempt < 5 { "no-match" } else { "lockout" };
                assert_eq!(sig.body[0].as_str(), Some(expected));
                break;
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    match root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "VerifyStart",
        vec![DbusValue::Uint32(1000)],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_LOCKOUT),
        other => panic!("expected Lockout, got {other:?}"),
    }

    // Properties.Set is rejected as read-only; Peer.Ping succeeds; Introspect tree works.
    match root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        DBUS_INTERFACE_PROPERTIES,
        "Set",
        vec![
            DbusValue::String(BIOMETRICS_INTERFACE.into()),
            DbusValue::String("LockedOut".into()),
            DbusValue::Variant(Box::new(DbusValue::Boolean(false))),
        ],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => {
            assert_eq!(name, ERR_PROPERTY_READ_ONLY)
        }
        other => panic!("expected PropertyReadOnly, got {other:?}"),
    }
    root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        DBUS_INTERFACE_PEER,
        "Ping",
        vec![],
    )
    .unwrap();
    for p in ["/", "/io", "/io/rouge", "/io/rouge/Biometrics"] {
        let xml = root
            .call(
                BIOMETRICS_BUS_NAME,
                p,
                DBUS_INTERFACE_INTROSPECTABLE,
                "Introspect",
                vec![],
            )
            .unwrap();
        assert!(xml.body[0].as_str().unwrap().contains("<node>"));
    }

    // Unknown ID deletion returns NotFound.
    match root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "Delete",
        vec![
            DbusValue::Uint32(1000),
            DbusValue::String("ffffffffffffffffffffffffffffffff".into()),
        ],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_NOT_FOUND),
        other => panic!("expected NotFound, got {other:?}"),
    }

    drop(watcher);
    drop(root);
    broker.shutdown();
    let _ = daemon.join();
}

#[test]
fn headless_desktop_reports_no_sensor_until_external_sensor_attaches() {
    let addr = unique_sock("headless");
    let broker = MockDbusBroker::start(addr.clone()).unwrap();
    let mock = Arc::new(MockBiometricsBackend::headless_desktop());
    let resolver = Arc::new(MockPeerResolver::with_default_root());
    let daemon = spawn_mock_daemon(&addr, Arc::clone(&mock), Arc::clone(&resolver)).unwrap();

    let mut root = DbusConnection::connect_with_uid(&addr, 0).unwrap();
    match root.call(
        BIOMETRICS_BUS_NAME,
        BIOMETRICS_OBJECT_PATH,
        BIOMETRICS_INTERFACE,
        "EnrollStart",
        vec![DbusValue::Uint32(1000), DbusValue::String("Index".into())],
    ) {
        Err(DbusError::RemoteError { ref name, .. }) => assert_eq!(name, ERR_NO_SENSOR),
        other => panic!("expected NoSensor, got {other:?}"),
    }

    mock.set_external_sensor(true);
    let st = root
        .call(
            BIOMETRICS_BUS_NAME,
            BIOMETRICS_OBJECT_PATH,
            BIOMETRICS_INTERFACE,
            "Status",
            vec![],
        )
        .unwrap();
    let dict = st.body[0].as_array().unwrap();
    assert_eq!(
        find_dict_entry(dict, "sensor-present").and_then(DbusValue::as_bool),
        Some(true)
    );
    assert_eq!(
        find_dict_entry(dict, "sensor-name").and_then(DbusValue::as_str),
        Some("Apple Touch ID (external)")
    );

    drop(root);
    broker.shutdown();
    let _ = daemon.join();
}

#[test]
fn linux_dbus_peer_resolver_fails_closed_without_negotiated_process_fd() {
    let addr = unique_sock("peer-res");
    let broker = MockDbusBroker::start(addr.clone()).unwrap();
    let control = DbusConnection::connect_with_uid(&addr, 0).unwrap();
    // MockDbusBroker declines NEGOTIATE_UNIX_FD, so unix_fd_negotiated is false.
    assert!(!control.unix_fd_negotiated);

    let empty = std::env::temp_dir().join(format!(
        "rouge-bio-empty-sys-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&empty);
    std::fs::create_dir_all(&empty).unwrap();

    let resolver = LinuxDbusPeerResolver::with_roots(control, &empty, &empty);

    // Without negotiated UNIX FD / ProcessFD, LinuxDbusPeerResolver MUST fail closed
    // for BOTH root and non-root (never falling back to GetConnectionUnixProcessID).
    let root_client = DbusConnection::connect_with_uid(&addr, 0).unwrap();
    assert!(resolver.resolve(&root_client.unique_name).is_err());

    let user_client = DbusConnection::connect_with_uid(&addr, 1000).unwrap();
    assert!(resolver.resolve(&user_client.unique_name).is_err());

    // Invalid/well-known sender names must fail closed immediately.
    assert!(resolver.resolve("io.rouge.Biometrics").is_err());
    assert!(resolver.resolve("").is_err());

    drop(user_client);
    drop(root_client);
    drop(resolver);
    broker.shutdown();
    let _ = std::fs::remove_dir_all(&empty);
}
