---
id: T1089
title: Clippy: kit's findings repaired, then a step of the workflow
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T23:11Z
parent: T1022
---

## Goal

Stage 3 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 4). kit/ never runs clippy, where the compositor, the portal and the touchpad treat its warnings as errors.

A first count found 3 errors in tests, 42 warnings to read, and 42 more only in node-host's test build.

The coordinator, 2026-12-23: "Only what clippy says, no other tidying. A line where clippy is wrong gets an allow with its reason, not a contortion." And: "The step in the workflow is a second commit on its own branch: it touches kit.yml, so the OS coordinator reads it first, and it waits behind T1034."

## Done when

- [ ] Clippy finds nothing in kit's workspace, tests and examples included, on Linux; what is left to a branch at work in the same lines is listed
- [ ] No behavior changes: each line is only what clippy asks for, or an allow with its reason
- [ ] The step in the workflow is written on a branch of its own, with its measured time, for the OS coordinator to read after T1034

## Log

- 2026-12-23T22:43Z Branch kit/t1089-clippy from kit/joint-e3 f7c7c3a09. A fresh count of that tree runs on a hosted runner: gh-51455974438.
- 2026-12-23T22:52Z A fresh count on kit/joint-e3: 48 lines to repair (3 of them the errors in tests), and 63 never-used functions that exist only in kit-node-host's test build (gh-51455974438, 370 s).
  - 42 of the 48 are repaired in b1b998c51, and the 63 with one line of its Cargo.toml: it holds no test, so no test build is made.
  - Six lines wait for T820, which changes them too: material.rs 55 to 58 (a doc list), shape.rs 79 (a type) and 350 (a nested if). The rest merges without a conflict with today's heads of T820, T1070 and T1086.
  - Clippy again and the core's tests: gh-51457636816.
- 2026-12-23T23:02Z A correction of the line before: 41 of the 48 were repaired in b1b998c51, not 42, and the never-used functions were still counted (gh-51457636816, clippy 360 s; the core's tests pass, 0 fail).
  - The painter's test compared constants with each other, so it could never fail: it takes the size from the function now.
  - kit-node-host's test build was still made for the library's benches, on by default: both are off now.
  - Both in 322699a5c; the next job shows whether they hold.
- 2026-12-23T23:11Z Both repairs hold (gh-51459338300): with the six waiting lines patched in, `cargo clippy --locked --workspace --all-targets -- -D warnings` ends with 0 findings.
  - The one full run on 322699a5c is started, x86_64 and macOS with it.
  - The step, measured after the debug check in one target folder: the check 65 s, clippy 330 s. Next: why it takes that long.
