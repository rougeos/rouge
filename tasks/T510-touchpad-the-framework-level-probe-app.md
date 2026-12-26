---
id: T510
title: Touchpad: the framework-level probe app and its log (split from stage 1)
status: done
owner: t510-touch-probe
area: kit
created: 2026-12-22
updated: 2026-12-24T07:44Z
---

## Goal

Touchpad stage 1 (T478) asks for a probe that shows and logs what an app receives for a scroll, a glide, a pointer move, a tap and a pinch, on our desktop as an app of the framework.

That half needs a log writer in the framework's renderer backend beside the scroll recorder (pointer moves, buttons and pinches, in the same format as the macOS probe's log), which means a renderer build and the renderer's current event types. It is split out of T478 so that the trace format, the replay, the recorder and the macOS probe can land first.

Starts after T478's first parts and the held input (T444) are on main, since both touch the same backend files.

## Done when

- [x] A probe app of the framework shows and logs what it receives for a scroll, a glide, a pointer move, a button and a pinch, in the same format as the macOS probe's log (the log's first line names its writer and level, "framework")
- [x] The log writer is off unless asked for, costs nothing when off, and writes nothing of the machine or the person
- [x] A check feeds a replayed trace to the headless compositor with the probe running and reads the probe's log; read by the coordinator and on main

## Log

- 2026-12-24T02:35Z assigned: t510-touch-probe
- 2026-12-24T02:37Z started
- 2026-12-24T02:37Z Plan (no renderer change needed: its window hook already gives moves, buttons, wheel with phase and pinch):
  - writer: kit/crates/backend-rune/src/probe_log.rs, beside scroll_record.rs, sharing its writer thread
  - asked for by KIT_PROBE_LOG=FILE (kit/docs/environment.md); off: no hook added, one OnceLock read an event; a Rust variable, so no entry in the interface lists
  - move, button, scroll (phase), pinch lines: the window events (the hook platform.rs already uses)
  - glide lines: the onScroll event sent to the app after a finger lift (momentum begin/change, dy from the offsets)
  - not given by the framework, so left out: hold, swipe, source of a point scroll, pinch angle and fingers
  - app: kit/apps/demo/src/touchpadProbe.tsx, an entry of the demo (no new workspace or lock change)
  - check: kit part probe-log 2; rouge-touchpad-trace makes replay-check and rouge-touchpad-replay sends it to the headless compositor; kit.yml compositor job builds both tools beside the compositor
- 2026-12-24T02:40Z af75fe8a5 pushed: the writer, the app, the check (part probe-log) and the workflow's two added tools. Hosted job gh-51493580014 builds it, runs the part and its neighbours, and puts three faults back.
- 2026-12-24T02:57Z First hosted job gh-51493580014: native module, clippy of the backend, typecheck, flick, pinch, held-scroll (31 pass) and lists (115 pass) fine; the probe app did not build (a message held an expression, D217), so probe-log and its faults judged nothing. Fixed in 0639b50ef; job gh-51495970410 runs.
- 2026-12-24T03:27Z Hosted job gh-51498164200 (8a2f122ab, arm64): clippy of the backend and typecheck clean; probe-log 10 PASS, 0 FAIL.
  - Three faults put back, each seen caught: no window events (probe-log.ready), no glide (probe-log.glide), a writer thread while off (probe-log.off).
  - The two touchpad tools build from nothing in 5 to 8 s there.
  - Head is 8ddc64ce9 (docs only since). Started a kit run of it (ci all), for the workflow change, x86_64 and macOS.
- 2026-12-24T04:32Z Read whole by the coordinator at 8ddc64ce9 and accepted. It lands with the next tree, after the OS coordinator has read the workflow's 14 lines. The two macOS reds of its run are the several-windows check that its base still had; the seventh tree has that repaired and is green there.
- 2026-12-24T04:36Z Kit run 51500485143 (8ddc64ce9, ci all): every job green on arm64 and x86_64, probe-log 10 PASS in behaviour-2 of both. The compositor job's two added tools take 7.5 s (arm64) and 8.6 s (x86_64) to build.
  - macOS jobs failed: os.mac.several.open and .front (both), os.mac.present.shipped.still (macos). Read as the base's own (T820's last repairs, 0f7928d33 and 3e752bd08, came after b6bda7b5b; the seventh tree 02425fd8d passed its macos job). Not proven by a run of this branch with them.
- 2026-12-24T04:36Z checked: A probe app of the framework shows and logs what it receives for a scroll, a glide, a pointer move, a button and a pinch, in the same format as the macOS probe's log (the log's first line names its writer and level, "framework")
- 2026-12-24T04:36Z checked: The log writer is off unless asked for, costs nothing when off, and writes nothing of the machine or the person
- 2026-12-24T06:16Z The agent's work is finished and its report sent to kit-coordinator: nothing more runs. Waiting on the coordinator to read kit run 51500485143 (its macOS jobs' red lines too) and land kit/t510-touch-probe at 8ddc64ce9.
- 2026-12-24T07:44Z checked: A check feeds a replayed trace to the headless compositor with the probe running and reads the probe's log; read by the coordinator and on main
- 2026-12-24T07:44Z done

## Result

On main in 17771ad6e: the probe app shows and records what the touchpad sends, and a replayed trace is read back in a check; kit run 51534947132 and desktop run 51534951840, read job by job. Real fingers are on the laptop's list.
