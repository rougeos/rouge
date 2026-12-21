---
id: T099
title: CI: compile the macOS build of the native module on every run
status: done
owner: CI agent
area: kit
created: 2026-12-17
updated: 2026-12-18T01:05Z
---

## Goal

Nothing compiles kit's macOS code before it lands:
- the workflow builds Linux only,
- and agents may not build on the owner's Mac,
- so a change to a macOS-only branch of the backend is first compiled when the coordinator rebuilds the owner's canvas,
- after stopping it (found 2026-12-17 with the scrolling default, whose macOS branch was reviewed by eye only).

Add a job on a hosted macOS runner that type-checks or builds the native module for macOS.

## Done when

- [x] A macOS job in kit.yml that fails when the macOS module does not compile, with its time measured.
- [x] kit/docs/ci.md says what it covers and what it does not (nothing is run or drawn there).
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:53Z assigned: CI agent
- 2026-12-17T22:53Z started
- 2026-12-17T22:53Z Started, on branch kit/t099 stacked on kit/t097 (both change kit.yml's header and the job list, and the same sections of kit/docs/ci.md).
- 2026-12-17T22:54Z Pushed kit/t099 (f914369): a job 'macos (arm64)' on macos-15 builds the native module with build-addon.sh (as build-mac does),
  - carries the renderer's macOS build as an artifact keyed kit-renderer-macos-arm64-<pin>-rust<toolchain> (renderer.sh now works with bsdtar), and prints a PASS or FAIL line with the time.
  - The x86_64 shard check job is dropped to keep a run at 16 jobs. First run (cold) started.
- 2026-12-17T23:13Z Run 50177750310 on kit/t099 green, all 16 jobs. macos (arm64) cold:
  - 9m17s for the job (macos-15, 3 CPUs, 7 GB, Xcode 16.4; toolchain 1.99.1 installed in 8 s; build 8m24s, the renderer's main crate included; packing 737 MB in 10 s, upload 21 s), started with the builds and ended at 9m17s, before the Linux test jobs (last arm64 job ended 14m after the push).
  - Result: a Mach-O arm64 library. Warm run dispatched.
- 2026-12-17T23:14Z Pushed a throwaway branch kit/t099-fail (a deliberate macOS-only type error in backend-rune's macOS module) to see the macOS job fail while Linux passes;
  - its run will be cancelled once the macOS job has reported, and the branch is not to land (the coordinator may delete it).
- 2026-12-17T23:20Z Warm run 50180955797: macos (arm64) 3m27s (artifact download 12 s, unpack 9 s, toolchain 9 s, build of our three crates 2m43s).
  - The failure probe's first run (50180991231) failed in the toolchain step, not on the probe: 'xcodebuild -version | head -1' under pipefail aborts xcodebuild when head closes the pipe (a race; it passed twice before).
  - Fixed on kit/t099 (935df3a), merged into kit/t099-fail, probe run again; the push to kit/t099 cancelled that branch's dispatched run after its macOS job had finished.
- 2026-12-17T23:30Z The probe proved the job: run 50182099566 (kit/t099-fail), macos (arm64) failed after 6m14s (cold) with 'FAIL error[E0308]: mismatched types' and 'FAIL macos.native-module: does not compile for macOS (exit 101)', while the Linux builds and tests of the same commit passed.
  - Run cancelled after that.
- 2026-12-18T00:02Z checked: A macOS job in kit.yml that fails when the macOS module does not compile, with its time measured.
- 2026-12-18T00:02Z checked: kit/docs/ci.md says what it covers and what it does not (nothing is run or drawn there).
- 2026-12-18T00:02Z kit/t099 merged kit/t097 in (1e725fd, a merge, no rewrite) and documents the macOS job in kit/docs/ci.md (2925eb1):
  - what it covers (our macOS-only code in the native module, the renderer's macOS code at the pin, the link) and not (nothing run or drawn, no Metal shaders, no x86_64 Macs, no patched renderer), cold 9m17s, warm 3m27s to 4m28s.
  - Final run started.
- 2026-12-18T00:19Z Final run on kit/t099 (50188629958, 2925eb1, which includes kit/t097) green, all 16 jobs; macos (arm64) 4m38s warm, last arm64 Linux job 13m10s after the push. Reported to the coordinator.
  - The throwaway branch kit/t099-fail is not to land. Not marked done.
- 2026-12-18T00:22Z Agent reports the macOS compile job finished on kit/t099 (2925eb1, stacked on kit/t097): cold 9m17s, warm 3m27s to 4m38s, and a deliberate macOS-only type error failed it (run 50182099566).
  - Not yet read or landed by the coordinator.
- 2026-12-18T00:48Z On the merged tree (run 50192056839, new renderer pin) the macOS job was cold: 10m52s (build 10m09s), ended 10m57s after the push, before the last arm64 Linux job (13m23s). Green.
- 2026-12-18T01:04Z Run 50195615396 (251e3b5): macos (arm64) warm at the new pin, 3m45s. Reported.
- 2026-12-18T01:05Z checked: Checked by the coordinator and on main.
- 2026-12-18T01:05Z done

## Result

A macOS job compiles the native module on every run (cold about 10 minutes, warm under 5, ending before the Linux jobs) and was seen to fail on a deliberate macOS-only type error while Linux passed.

Nothing is run or drawn there. Read by the coordinator in run 50195615396; on main as 76969ea.
