---
id: T2809
title: Terminal: ask before several lines are pasted into a program that would run each at once
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T09:16Z
parent: T2721
---

## Goal

A shell runs each line of a paste at once unless it asked for pastes to be marked. Most shells ask, some programs do not.

The proposal: nothing is sent until the person has said Paste to "These lines may run at once". Cancel is the default. To be settled before Terminal ships.

## Done when

- [ ] The control hands a paste with a line break to the app first, with the number of lines, when the program has not asked for marked pastes
- [ ] The owner has seen the question's look in Terminal
- [ ] A program that marks pastes gets them as today, with no question

## Log

- 2026-12-31T05:33Z started: Started. First the names an app would use, for Apps to agree to; then the control's half.
- 2026-12-31T05:37Z Names proposed for an app (sent to the apps' coordinator):
  - `onConfirmPaste(paste: { lines: number }): Promise<boolean>`, a required prop of `TerminalView`. True pastes, false (or a failed promise) sends nothing.
  - `onConfirmPaste={({ lines }) => new Promise(answer => setAsked({ lines, answer }))}`
  - The app is not handed the text: the question needs the number only, and the clipboard may hold a password.
  - A waiting paste is dropped by reset, by the view going and by "over"; a further paste is ignored meanwhile; if the program asks for marked pastes meanwhile, a yes sends it marked.
- 2026-12-31T05:38Z Apps agrees to the names, with one addition from them: `signal: AbortSignal` beside `lines`.
  - It aborts when a waiting paste is dropped (reset, input over, view gone), not once the app has answered; an answer after it sends nothing.
  - Added.
- 2026-12-31T05:39Z Built on kit/t2809-paste-lines (17b306fcae), with the signal. Docs and change note with it.
  - The handle's session tests pass (20). Engine, core, view and type checks are running on hosted arm64 (52910049775) and x86_64 (52910064175), each then run again with the change taken out.
- 2026-12-31T05:53Z The first hosted runs (arm64 52910049775, x86_64 52910064175) were red, from my side, on 17b306fcae.
  - The engine's test file did not compile (an import inside two functions only), so none of the new engine tests had run; clippy was also not installed in that job.
  - Repaired. The engine tests (31) and core tests (51) now pass in a build machine here, and 7 of the engine's fail with the change taken out. Both processors are being run again.
- 2026-12-31T06:04Z Green at b890570cb3 on hosted arm64 (52911692486) and x86_64 (52911703850): type check, handle 36 JS checks, core 51, engine 31, hostile 2, view 16, clippy on core and engine, node module compiles.
  - With the change taken out in the same jobs, for their own reasons: 4 JS checks, 7 engine tests and 1 view test fail.
  - Ready for the coordinator's reading. Not run: the whole kit workflow, and no real window. The question's look is for Terminal (T507).
- 2026-12-31T06:09Z Repaired the race the coordinator's reading asked about (b3fc3e8216): a paste said to be dropped before its question came is not asked about.
  - One new JavaScript test, red without the repair. Type check and the components' JavaScript tests (389 pass, 1 skipped) on hosted arm64, 52913215354. No Rust changed.
- 2026-12-31T06:09Z assigned: kit-coordinator
- 2026-12-31T06:09Z Read whole by the coordinator and accepted for the 85th build at b3fc3e8216.
- 2026-12-31T06:15Z Joined into the 85th build.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
