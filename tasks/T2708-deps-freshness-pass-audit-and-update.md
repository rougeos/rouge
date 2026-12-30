---
id: T2708
title: Deps freshness pass: audit and update Apple Silicon Rust dependencies
status: done
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T03:48Z
---

## Goal

Owner request (2026-12-29): audit and update Rust dependencies in hardware/apple/biometrics/Cargo.lock and hardware/apple/sep/Cargo.lock (plus any active rouge-mac Rust crates), keeping notices/licenses and builds green.

## Done when

- [x] hardware/apple/biometrics and hardware/apple/sep Cargo.lock files are audited and updated with builds, tests, and license checks green

## Log

- 2026-12-30T03:31Z started
- 2026-12-30T03:48Z checked: hardware/apple/biometrics and hardware/apple/sep Cargo.lock files are audited and updated with builds, tests, and license checks green
- 2026-12-30T03:48Z Audited Apple Silicon Rust workspaces: hardware/apple/sep has zero external crates (std-only, 0 updates); updated hardware/apple/biometrics/Cargo.lock (libc 0.2.191 -> 0.2.192, proc-macro2 1.0.107 -> 1.0.113, syn 3.0.10 -> 3.0.12; zero held-back major upgrades). Verified in OrbStack Linux (RUSTFLAGS=-D warnings, --locked): biometrics debug+release (--no-default-features and --features mock) PASS, sep (--no-default-features and --features mock + e2e) PASS, notices.py --files and --under hardware PASS.
- 2026-12-30T03:48Z done

## Result

Updated hardware/apple/biometrics/Cargo.lock (libc 0.2.192, proc-macro2 1.0.113, syn 3.0.12; hardware/apple/sep remains zero-dependency); all Linux debug/release Rust tests and notices checks pass.
