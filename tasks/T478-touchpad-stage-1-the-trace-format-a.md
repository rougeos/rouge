---
id: T478
title: Touchpad, stage 1: the trace format, a recorder, a replay and a probe app
status: done
owner: t271-touchpad
area: kit
created: 2026-12-22
updated: 2026-12-22T16:27Z
---

## Goal

Stage 1 of the touchpad pipeline (the design is desktop/compositor/docs/proposals/touchpad.md, sections 9 and 10; D222).

The owner, 2026-12-22, on the design: "Go with all the stages."

Nothing changes for a person in this stage. It builds what every later stage is measured with: a format for a recorded touchpad trace, a recorder as a development tool, a replay that feeds a trace back without hands, and a small probe app that shows what an app receives, on our desktop and on macOS.

Clean room, the owner's word on T271 (2026-12-21): "we'll probably go for our own lib for max control. But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion." Values and behavior come from public documentation and from what can be observed from outside through public interfaces; no code or tables copied from another system or library.

## Done when

- [ ] desktop/touchpad/ exists as its own Cargo workspace (no build shared with the compositor or the renderer), MIT, with the trace format written down and versioned, and unit tests.
- [ ] The recorder reads a touchpad's contacts on a development machine and writes a trace; the replay feeds a trace to the headless compositor at its recorded timing, and a check replays one trace twice and gets the same events both times.
- [ ] The probe app shows and logs what an app receives for a scroll, a glide, a pointer move, a tap and a pinch: on our desktop as a kit app, and on macOS through public interfaces only; what it logs is one format on both.
- [ ] A device's name, ids and per-device figures stay out of tracked files; a trace recorded on real hardware is kept untracked until the coordinator has said where such traces may live. Numbers measured on macOS stay out of tracked files until the owner has answered that question.
- [ ] The desktop workflow runs the new workspace's checks, with their measured time in the check's table; read by the coordinator and on main.

## Log

- 2026-12-22T13:12Z started
- 2026-12-22T13:16Z Started. Plan sent to the coordinator before any code:
  - workspace desktop/touchpad/ with trace, record and replay crates
  - trace format v1 (JSON lines, one whole state per kernel frame, the stock library's own events beside the contacts)
  - the replay through the headless compositor's test requests
  - a probe log format shared by a kit app on our desktop and a Swift AppKit probe on macOS
  - Waiting for the coordinator's answer.
- 2026-12-22T13:17Z The coordinator approved the plan with answers and conditions:
  - the test requests' small changes (time_us, relative motion) behind the same gate
  - both Linux writers, each log naming its writer and level
  - the Swift probe at desktop/touchpad/probe/macos/
  - the workspace's checks in a job of their own
  - order: format, generator, reader; then replay and the twice-equal check; then the recorder; then the probes
- 2026-12-22T13:30Z First pieces pushed to kit/t478-touchpad-stage1 (e4d4130f, [skip ci]):
  - desktop/touchpad/, its own workspace (MIT), with the trace format v1 (docs/trace-format.md), its reader, writer and generator of synthetic traces on an invented pad
  - rouge-touchpad-replay, which sends a trace's library events through the headless compositor's test requests at their recorded times
  - test_motion (to a place, or by an amount) and test_button take time_us, behind the same test-input gate
  - the probe client writes the probe log (docs/probe-log.md, protocol level)
  - the check's step touchpad_replay, run by a new job of the desktop workflow, touchpad (arm64)
  - A finding on the remote build machine: serde_json's default parser read some numbers back one unit off in the last place, so a trace did not round-trip; its float_roundtrip feature is now on.
- 2026-12-22T13:32Z The remote build machine's two slots were busy for over ten minutes, so the check goes to the desktop workflow instead: pushed for a run.
- 2026-12-22T13:35Z Pushed 1dc9e387 for a desktop workflow run:
  - the recorder (desktop/touchpad/record/): a development tool, never in an image; reads one node, refuses keyboards and touchscreens, never grabs; its decoder follows the kernel's documented protocol and is unit-tested with events made by hand
  - a fault of mine mended: the lock file pushed in e4d4130f had a stray line at its end
  - Runners are busy: the run is queued.
- 2026-12-22T13:40Z The macOS probe (desktop/touchpad/probe/macos/probe.swift, public AppKit interfaces only) built and smoke-tested on the macOS test VM with synthetic input: moves, a click, a finger scroll with its phases and a wheel's click came back in the probe log. Touches, pinches and real momentum need a trackpad. Pushed 1ef0946d [skip ci].
- 2026-12-22T13:40Z Waiting: the desktop run 51071116951 (at 1dc9e387) has been queued for about 20 minutes at its first job; the organization's runners look full. Trying the remote build machine beside it.
- 2026-12-22T13:42Z The coordinator, on the agent's question: the probe as an app of the framework (the kit half of item 3) is split out as T510-, to start after this task's first parts and the held input are on main, since it needs a renderer build and touches the backend files those change. This task's item 3 is met here by the macOS probe and the log format; the framework half is T510-'s.
  - Reported by the agent at 1ef0946d: trace format v1 with reader, writer, generator and unit tests; the replay and its twice-equal check as a new job of the desktop workflow; the recorder; the macOS probe, built and smoke-tested on the macOS test VM. Not verified yet: its workflow run is waiting for an x86_64 runner; the compositor side, the recorder and the lint have not compiled anywhere.
- 2026-12-22T13:44Z Remote build machine, at 1ef0946d: everything compiled.
  - the touchpad workspace's 18 unit tests pass (trace 11, replay 2, recorder 5)
  - the compositor and its probe build; its clippy is clean
  - touchpad_replay passes on pixman and gles, 5.1 s each: the two replays gave the client the same 67 events
  - the recorder had one lint, fixed in d936e883 (pushed; the queued run is replaced by one at that head)
  - The coordinator moved the kit probe app (framework level) to its own task, after T444 lands. The macOS test VM's session t478-probe is ended; its folder ~/rouge-test/t478 is kept.
- 2026-12-22T13:45Z Remote build machine at d936e883: the recorder's lint is clean; the 18 unit tests pass; the recorder refuses a node that is not an input device; the compositor steps that use the changed test requests (scrolling, holds, first_click, corner_grips) pass on pixman beside touchpad_replay. Waiting for the desktop workflow's run at d936e883, queued behind the organization's runner shortage.
- 2026-12-22T14:00Z Report sent to the coordinator. The desktop run 51072780593 at d936e883 was still queued (runner shortage) when this session ended; its result is for the coordinator to read.
- 2026-12-22T14:01Z The agent's session has ended with its report: everything compiles and passes on the remote build machine at d936e883 (18 unit tests; the replay check on both renderers, two replays giving the client the same 67 events; the compositor steps that use the changed test requests). The desktop workflow's run 51072780593 has not had a runner yet. The coordinator reads that run when it ends (the new job's time, the four existing parts as on main) and lands the work.
  - Not verified by anyone yet: the recorder on a real touchpad; on macOS, touches, pinches and real momentum, which need a trackpad.
- 2026-12-22T14:14Z Run 51072780593 at d936e883: its plan job passed (touchpad job and the four parts chosen); all five jobs still queued for a runner after about 30 minutes, past the run's usual length plus ten minutes. Left to the coordinator to read when the runners free.
- 2026-12-22T15:02Z Desktop run 51072780593 on d936e883 read by the coordinator: the four compositor parts passed in 441 to 466 s, as on main. The new job 'touchpad (arm64)' took 101 s and failed in one check, the same way on both renderers: the two replays gave the client 67 and 68 events, the second log starting with one pointer move to the window's middle that the first does not hold.
  - The coordinator's reading, not yet proven: the pointer's reset before a replay falls before log 1 starts and after log 2 starts, so it is the check's order, not the replay. The agent was woken to prove which, fix it without a sleep and without loosening the comparison, run the step 20 times on the remote machine, then push once.
- 2026-12-22T15:02Z The coordinator's report: run 51072780593 failed in the touchpad job, the twice-equal check on both renderers (log 2 had one more event, a move to the window's middle, first). The four compositor parts passed. Investigating.
- 2026-12-22T15:07Z The failure's cause, as read from the probe's code: before replay 2 the pointer moves inside the window, so the compositor sends a motion (before replay 1 it only enters, which the log does not write). The probe takes its next command as soon as its input is readable, and the compositor flushes a client's events after it has answered the control request, so the log could start before the probe had read that move. It passed 40 of 40 on the remote machine at d936e883 (18 cores, and pinned to one core): there the flush always won. Fix (7e0ba4e9, not pushed): log and log-stop start with a roundtrip; the check reads the pointer's place from the client before each replay. A deterministic reproduction (the probe's reading held with freeze) is running on the remote machine before and after the fix, then 20 runs a renderer. Merged origin/main (2862fb2c): under desktop/ main changed only docs, none of this branch's files.
- 2026-12-22T15:13Z The failure is reproduced and fixed, pushed as 2862fb2c; desktop run 51092373871 is queued.
  - Reproduction, deterministic, on the remote machine at d936e883: with the probe's reading held (freeze) across the move to the middle and the log's start, the log began with that move, the same extra first event as on the runner. Unheld, nothing was logged. On that machine the compositor's flush always came before the probe's next command (40 of 40 passes, free and pinned to one core); on the runner it did not.
  - Fix (7e0ba4e9): the probe's log and log-stop start with a roundtrip, so everything the compositor sent before them has been read first; the check asks the client for the pointer's place before each replay. The comparison is as strict as before.
  - With the fix: the held case logs nothing; touchpad_replay passed 20 of 20 on pixman and 20 of 20 on gles.
  - Merged origin/main (2862fb2c): under desktop/ main changed only three proposal documents, none of this branch's files; nothing merged from both sides.
- 2026-12-22T16:04Z Read by the coordinator and landed on main (67b19e04), from run 51092373871 on 2862fb2c: the new touchpad job 122 s, green; its replay lines pass on both renderers (two replays give the client the same 67 events, the scrolls end in their stops, the tap's and the press's clicks, the pinch left out and said so); the compositor's four parts 525, 653, 523 and 739 PASS, no FAIL, no UNJUDGED. The merge with main's later changes to the control socket was clean; main's desktop run on the merged tree is read next.
- 2026-12-22T16:07Z What comes next on this line, decided by the coordinator: stage 3 (the compositor's glide engine) does not start before the owner answers T479, its input side included. The recordings it will need on real hardware are asked of the Mac coordinator, who read the request against its area's rules and found it clean (the kernel's ordinary input events, kept untracked); the commands are passed on. The gestures themselves are the owner's, at a time of their choosing.
- 2026-12-22T16:27Z Main's desktop run 51104177419 on 67b19e04 (the merged tree) read by the coordinator: the touchpad job 131 s, 31 PASS; the compositor's four parts 525, 654, 523 and 740 PASS; no FAIL, nothing unjudged.
- 2026-12-22T16:27Z done

## Result

Stage 1 is on main as 67b19e04: a trace format, a recorder, a replay through the compositor and a probe, with the replay checked on both renderers in the desktop workflow's own job. Read on the branch's run and on main's run of the merged tree. Stage 3 waits for the owner's answer on T479; recordings on real hardware are asked of the Mac coordinator.
