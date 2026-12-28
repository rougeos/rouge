---
id: T2075
title: Files — Identify a confirmed crash on the next manual launch
status: in-progress
owner: t1806-apps-again
area: kit
created: 2026-12-27
updated: 2026-12-27T21:40Z
blocked: Files uses the call in T1678, not on main yet; then a start by hand after a crash, on an image with the forty-second desktop.
parent: T1678
---

## Goal

Files was showing two folders when its process crashed. On the next manual launch, Files needs to know which run crashed so it can offer those windows once (T1678, D559). A normal quit, sign-out, system restart, lost compositor or an unknown end must not cause a prompt.

The live AppEnd record can mean a crash or memory pressure and expires when the next run starts. The placement answer from T1771 only says whether a desktop restore remains possible.

Identify the smallest supported way to tie evidence of a crash to the particular previous run and distinguish a manual launch from a desktop restore or background start. Tell Apps which events are certain and which must stay unknown.

## Done when

- [ ] Show a genuine app crash followed by a manual launch and the non-crash cases. Cover a reused placement, a second launch and stale or absent evidence.
- [x] Document the interface or existing route, how Files can identify the right run, and its limits. Send the result to Apps.

## Log

- 2026-12-27T13:44Z assigned: t1806-apps-again
- 2026-12-27T13:44Z started
- 2026-12-27T13:44Z Started the reading: what tells a real crash from other ends, and how an app can know it was its own last run. No code until the coordinator has answered.
- 2026-12-27T13:51Z Read and tried; no code. apps.runs cannot do it: the end is seen only by a helper that listens then, lives in the process that died, and is dropped at the app's next start (Files is kept, so 1 s later); its 'fault' also holds memory kills.
  - Probe run 52117814259 (systemd 255, user units): SEGV and ABRT give core-dump; KILL gives signal; stop gives success; a stop that times out gives timeout; a memory limit gives oom-kill; exit 1 and 101 give exit-code; a crash during a stop still gives core-dump; ExecStopPost gets result, signal and the run's id before the restart.
  - Proposal sent to the Kit coordinator; waiting for the answer.
- 2026-12-27T13:56Z Apps asked about windows the person closed and about background restarts. Added to the proposal: the framework records which window ids a run still shows, and the record stays until the app clears it. Still waiting for the coordinator; no code.
- 2026-12-27T13:57Z Plan accepted: an offer only after a certain crash (a fault signal, in a run that showed a window and had not begun to close); everything else is unknown and makes no offer. The framework keeps the ids of the windows a run shows, so a window the person closed is never offered. Being built, for the forty-second version.
- 2026-12-27T13:57Z The coordinator said go. Building on kit/t2075-crashed-run from main.
- 2026-12-27T14:12Z Built on kit/t2075-crashed-run (5e994bcf9): record in the unit's stop-post, currentRun/crashedRun/forgetCrash, activate.isByPress. 230 react tests and tsc pass on the Mac, each new record test seen red with its fault. The Rust part, the interface lists and the real-unit check are on a hosted run (gh-52120525219); not read yet.
- 2026-12-27T14:22Z A Rust panic in the drawing loop ends the app by SIGABRT (exit 134), so it counts as a crash: tried with a throwaway panic on a hosted runner, gh-52121730495.
- 2026-12-27T14:58Z Handed in: kit/t2075-crashed-run at 41d8e5242. Run 52121312209: arm64 passed, x86_64 partly still running. Real user units 26/26, nine faults each seen red (run 52124804465).
- 2026-12-27T14:58Z checked: Document the interface or existing route, how Files can identify the right run, and its limits. Send the result to Apps.
- 2026-12-27T14:58Z Done-when 1: genuine and non-crash ends and stale evidence are shown by the real-unit check. Not shown: the manual launch through Files, and a reused placement (Files' side, T2077).
- 2026-12-27T15:05Z Run 52121312209 passed in full, both processor types.
- 2026-12-27T16:40Z On main with the forty-second version (c8de522f3). Left is the side of Files (T2077): the start by hand after a crash, and a reused window place.
- 2026-12-27T16:40Z blocked: Files' side, T2077: the start by hand after a crash, with a really installed app.
- 2026-12-27T21:40Z blocked: Files uses the call in T1678, not on main yet; then a start by hand after a crash, on an image with the forty-second desktop.
