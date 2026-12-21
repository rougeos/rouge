// SPDX-License-Identifier: MIT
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

    let _ = fs::remove_dir_all(&state_dir);
}
