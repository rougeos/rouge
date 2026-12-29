// SPDX-License-Identifier: GPL-3.0-only
//! End-to-end integration tests for `rouge-machine-secret-apple`.

use std::fs;
use std::process::Command;

#[test]
fn machine_secret_cli_binary_contract_probe_derive_describe_clear() {
    let bin = env!("CARGO_BIN_EXE_rouge-machine-secret-apple");
    let state_dir = std::env::temp_dir().join(format!(
        "rouge-machine-secret-e2e-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&state_dir);
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(state_dir.join("aurora-sep-keybag.bin"), b"kernel-keybag").unwrap();
    fs::write(state_dir.join("stale-userspace.tmp"), b"remove-me").unwrap();

    // 1. probe --wait 1 -> exit 0, prints "apple"
    let probe = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "probe", "--wait", "1"])
        .output()
        .unwrap();
    assert!(
        probe.status.success(),
        "probe stderr: {}",
        String::from_utf8_lossy(&probe.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "apple");

    // 2. derive LABEL -> exact 32 non-zero raw bytes on stdout, empty stderr, deterministic
    let d1 = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "derive", "rouge machine-area v1"])
        .output()
        .unwrap();
    assert!(
        d1.status.success(),
        "{}",
        String::from_utf8_lossy(&d1.stderr)
    );
    assert_eq!(d1.stdout.len(), 32);
    assert!(!d1.stdout.iter().all(|&b| b == 0));
    assert!(d1.stderr.is_empty());

    let d2 = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "derive", "rouge machine-area v1"])
        .output()
        .unwrap();
    assert!(d2.status.success());
    assert_eq!(d1.stdout, d2.stdout);

    let d_other = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "derive", "rouge machine-id v1"])
        .output()
        .unwrap();
    assert!(d_other.status.success());
    assert_eq!(d_other.stdout.len(), 32);
    assert_ne!(d1.stdout, d_other.stdout);

    // Empty label rejected with non-zero exit and zero stdout bytes
    let d_empty = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "derive", ""])
        .output()
        .unwrap();
    assert!(!d_empty.status.success());
    assert!(d_empty.stdout.is_empty());

    // 3. describe -> reports apple-sep, bus-protected=yes, boot-state=none
    let desc = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "describe"])
        .output()
        .unwrap();
    assert!(desc.status.success());
    let desc_out = String::from_utf8_lossy(&desc.stdout);
    assert!(desc_out.contains("machine-bound=yes\n"));
    assert!(desc_out.contains("backend=apple-sep\n"));
    assert!(desc_out.contains("bus-protected=yes\n"));
    assert!(desc_out.contains("boot-state=none\n"));
    assert!(desc_out.contains("clear-supported=yes\n"));

    // describe --json must be rejected as an unexpected argument (exit 2)
    let desc_json = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "describe", "--json"])
        .output()
        .unwrap();
    assert_eq!(desc_json.status.code(), Some(2));
    assert!(desc_json.stdout.is_empty());

    // 4. clear -> calls SEP_KEY_CLEAR only; leaves all files in ROUGE_KEEPER_STATE untouched
    let clr = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "clear"])
        .output()
        .unwrap();
    assert!(
        clr.status.success(),
        "{}",
        String::from_utf8_lossy(&clr.stderr)
    );
    assert!(clr.stdout.is_empty());
    assert!(state_dir.join("aurora-sep-keybag.bin").exists());
    assert!(state_dir.join("stale-userspace.tmp").exists());

    // Invalid ROUGE_KEEPER_STATE values must exit 2
    for bad_state in ["", " /tmp/rouge-padded ", "/tmp/rouge-trailing/", "relative/state"] {
        let out = Command::new(bin)
            .env("ROUGE_KEEPER_STATE", bad_state)
            .args(["--mock", "probe", "--wait", "1"])
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(2),
            "K3: invalid ROUGE_KEEPER_STATE={bad_state:?} must exit 2"
        );
    }

    // Wait > 3600 must exit 2 without panic
    let bad_wait = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "probe", "--wait", "3601"])
        .output()
        .unwrap();
    assert_eq!(bad_wait.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&bad_wait.stderr).contains("panicked"));

    // K5: for clear, invalid ROUGE_KEEPER_STATE and extra arguments must exit 1 (not 2)
    let clear_extra = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", &state_dir)
        .args(["--mock", "clear", "extra"])
        .output()
        .unwrap();
    assert_eq!(
        clear_extra.status.code(),
        Some(1),
        "K5: clear with extra arg must exit 1 (not 2)"
    );
    let clear_bad_env = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", "")
        .args(["--mock", "clear"])
        .output()
        .unwrap();
    assert_eq!(
        clear_bad_env.status.code(),
        Some(1),
        "K5: clear with invalid ROUGE_KEEPER_STATE must exit 1 (not 2)"
    );

    let _ = fs::remove_dir_all(&state_dir);
}

#[cfg(unix)]
#[test]
fn k7_non_utf8_cli_arg_exits_2_without_panic() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let bin = env!("CARGO_BIN_EXE_rouge-machine-secret-apple");
    let bad_arg = OsStr::from_bytes(b"\xff\xfe");
    let out = Command::new(bin).arg(bad_arg).output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(2),
        "K7: non-UTF-8 arg must exit 2, got {:?}, stderr={}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("panicked"),
        "K7: non-UTF-8 arg must not panic: {stderr}"
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn l2_real_binary_non_apple_host_probe_exits_1_before_arg_and_env_validation() {
    let Ok(compat) = fs::read("/sys/firmware/devicetree/base/compatible") else {
        return;
    };
    let entries: Vec<&[u8]> = compat.split(|&b| b == 0).filter(|e| !e.is_empty()).collect();
    if entries.is_empty() || entries.iter().any(|e| e.starts_with(b"apple,")) {
        return;
    }

    let bin = env!("CARGO_BIN_EXE_rouge-machine-secret-apple");

    // 1. probe --wait 3601 on NonApple host -> exit 1 (no --mock)
    let out = Command::new(bin)
        .args(["probe", "--wait", "3601"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "L2 e2e: expected exit 1 on NonApple host for `probe --wait 3601`, stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());

    // 2. ROUGE_KEEPER_STATE="" probe --wait 3601 -> exit 1
    let out = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", "")
        .args(["probe", "--wait", "3601"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "L2 e2e: expected exit 1 on NonApple host with empty ROUGE_KEEPER_STATE, stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());

    // 3. Invalid ROUGE_KEEPER_STATE + invalid --wait + unknown arg -> exit 1
    let out = Command::new(bin)
        .env("ROUGE_KEEPER_STATE", " /padded ")
        .args(["probe", "--wait", "bogus", "--unknown"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "L2 e2e: expected exit 1 on NonApple host with invalid env and args, stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
}
