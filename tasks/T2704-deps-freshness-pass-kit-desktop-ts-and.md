---
id: T2704
title: Deps freshness pass: Kit & Desktop TS and Rust dependencies
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
---

## Goal

Owner request (2026-12-29): do a dependency freshness pass across Kit/Desktop TS and Rust workspaces:

- TS: update root package.json and workspace package.json dependencies to latest compatible exact versions (coordinating with T2696 Yarn 4.19.0 + vite-plus 1.12.0 migration and noting any version bumps that OS os/elements/kit/tools/npm-packages.bst needs in T2698).
- Rust: audit and update Cargo dependencies across kit/Cargo.lock, desktop/compositor/Cargo.lock, desktop/portal/Cargo.lock, desktop/system/Cargo.lock, desktop/touchpad/Cargo.lock, desktop/web-runtime-eval/sandbox-probe/Cargo.lock, kit/tests/bench/autocorrect/dictcheck/Cargo.lock, and tools/agentcom/Cargo.lock. Keep rougeos/rune on its gated D215/T385 cadence and coordinate any Smithay bump with OS.
- Verify notices.py, settings-notices.toml, desktop/system/tests/licences.py, and full CI suites stay green.

## Done when

- [ ] Root TS workspace dependencies are updated to latest compatible exact versions with zero install warnings
- [ ] All Kit and Desktop Cargo.lock workspaces are updated cleanly (excluding gated D215 rune fork pin) with no known security advisories
- [ ] Notices/license checks and full Kit + Desktop CI suites pass on both architectures and macOS

## Log

- 2026-12-30T03:31Z started
- 2026-12-30T03:43Z Rust half, list and updates on kit/t2704-rust-deps (not yet verified by a run). Compatible updates: kit 50-odd crates, compositor, portal, system about 15-26 each, touchpad 3, agentcom 7; sandbox-probe and dictcheck have nothing behind.
  - Majors taken: sha2 0.10 to 0.11 (kit-intl, its one user), rusqlite 0.37 to 0.44 (agentcom).
  - Held: zbus 6 (compositor, portal, system move together with the OS services); napi 3.17/3.8/2.7 exact pins (their license lines are under os/files/license-texts); js-sys/wasm-bindgen in kit (newer js-sys puts Tokio in kit's lock, which locks.py refuses); CEF, Smithay and the renderer at their pins.
- 2026-12-30T03:51Z Rust half pushed (kit/t2704-rust-deps at bf81783ca4). Started: full kit run (x86_64 and macOS too), full desktop run (both processors), a hosted job for sizes and build times; agentcom tests and clippy passed on macOS. Local checks pass: locks.py, desktop/system licences.py (its README list updated), notices.py.
- 2026-12-30T04:17Z Rust half handed over at bf81783ca4: desktop run 52673848840 passed on both processors; kit run 52673842293 green on arm64 and macOS, x86_64 and macos-27 still running. Note in build/handoff-kit/T2704.md.
- 2026-12-30T04:53Z The Rust half has joined the 79th build. Runs 52673842293 and 52673848840 had no failure on both architectures. The TypeScript half waits for the move to Yarn (T2696).
- 2026-12-30T06:52Z The Rust half is on main with the 79th build (1aee2b5fa9).
- 2026-12-30T09:35Z TypeScript half started on kit/t2704-ts-deps from origin/main.
- 2026-12-30T09:47Z TypeScript half pushed on kit/t2704-ts-deps at f2e3cab8bf: vite 8.4.5, magic-string 1.5.3, @types/react 19.3.4, Lucide 1.96.0, TypeScript 7.1.2, oxc-parser 0.164.0; no install warning, types and unit tests pass, bundle sizes unchanged. Full kit and desktop runs started; commit sent to the apps coordinator.
- 2026-12-30T10:37Z TypeScript half ready at f2e3cab8bf (kit/t2704-ts-deps). Full runs read job by job: kit 52724303549 (arm64, x86_64, macOS, macOS 27) and desktop 52724308654 (arm64, x86_64), no FAIL line. Apps tested the same commit: five suites passed.
- 2026-12-30T10:38Z TypeScript half read by the coordinator at f2e3cab8bf: right. Both full runs are green on both processors (52724303549, 52724308654), read job by job. It goes in Build 82, together with the base's pins of oxc-parser and magic-string, so that the image builds with what the checks tested.
  - Left as it is: the evaluation folder with Electron, which is outside the workspace and in no image.
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
