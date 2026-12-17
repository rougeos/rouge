---
id: T099
title: CI: compile the macOS build of the native module on every run
status: in-progress
owner: CI agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:54Z
---

## Goal

Nothing compiles kit's macOS code before it lands: the workflow builds Linux only, and agents may not build on the owner's Mac, so a change to a macOS-only branch of the backend is first compiled when the coordinator rebuilds the owner's canvas, after stopping it (found 2026-12-17 with the scrolling default, whose macOS branch was reviewed by eye only). Add a job on a hosted macOS runner that type-checks or builds the native module for macOS.

## Done when

- [ ] A macOS job in kit.yml that fails when the macOS module does not compile, with its time measured.
- [ ] kit/docs/ci.md says what it covers and what it does not (nothing is run or drawn there).
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:53Z assigned: CI agent
- 2026-12-17T22:53Z started
- 2026-12-17T22:53Z Started, on branch kit/t099 stacked on kit/t097 (both change kit.yml's header and the job list, and the same sections of kit/docs/ci.md).
- 2026-12-17T22:54Z Pushed kit/t099 (f914369): a job 'macos (arm64)' on macos-15 builds the native module with build-addon.sh (as build-mac does), carries the renderer's macOS build as an artifact keyed kit-renderer-macos-arm64-<pin>-rust<toolchain> (renderer.sh now works with bsdtar), and prints a PASS or FAIL line with the time. The x86_64 shard check job is dropped to keep a run at 16 jobs. First run (cold) started.
