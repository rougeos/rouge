---
id: T239
title: Compositor: outside review of the first stage before it enters an image
status: done
owner: kit coordinator
area: kit
created: 2026-12-19
updated: 2026-12-19T04:13Z
---

## Goal

Before our compositor (desktop/compositor/, T236) enters an image: a review by two outside harnesses, one reading for correctness and one for security, as the working rules ask for anything that every local process can reach.

The compositor is the boundary between apps:
- what one client can learn about or do to another,
- what a hostile client can do to the compositor (requests out of order, huge sizes, floods, a client that never reads),
- the control socket,
- the session's side (environment, notify socket, files in the runtime folder).

The material is sent with the project's names replaced and nothing but the crate's sources.

Findings that are real become fixes on a branch, each with a check where one can hold it.

## Done when

- [x] Both reviews run and read by the coordinator; each finding judged real or not, with the reason.
- [x] The real ones fixed and on main, with checks.

## Log

- 2026-12-19T03:21Z Started: the crate's sources (2,878 lines) copied to a neutral scratch folder with the project's names replaced and a self-contained brief;
  - two outside harnesses reading it, one for correctness and one for security, each with its input closed. Their output is read by the coordinator when they end (a wait of 40 minutes at most).
- 2026-12-19T03:21Z started
- 2026-12-19T03:25Z The first outside review is back (read by the coordinator):
  - twenty findings of correctness, ranked, each with its trigger and smallest fix:
  - among them a failed render that leaves the desktop without a next frame, a lost page-flip completion that blocks every later frame, rendering queued without waiting for its synchronization point, a window that unmaps and stays recorded as mapped, presentation feedback collected a frame late,
  - a closed popup left on screen on an idle desktop, repeated maximize or decoration requests left without the configure the protocol requires, the first click on a new window under a still pointer lost, a touchpad scroll that never sends its stop, and two faults in the control socket's queue.
  - It read every source and the library's code at the pin, and said it did not do the security reading (not worked around; the second harness has that reading, still running; its first attempt ended without reading anything and was started again with the sources in the prompt).
  - The compositor's agent judges each finding against the code and fixes the real ones, with a headless check wherever one can hold it.
- 2026-12-19T03:26Z Started: branch kit/t239 from main a8b0d254. Plan: a scripted Wayland client for the headless check, then each finding: failing check first, fix, check passes.
- 2026-12-19T03:29Z The second outside review is back (read by the coordinator; it needed the sources in the prompt, its first attempt read nothing): eighteen findings from the security reading.
  - The ones that matter most: a popup grab is granted to any client with any serial, even one with no mapped window, which gives it the keyboard and the clipboard;
  - layer-shell is offered to every client, so any app can cover the screen; a window maps and takes the focus from a geometry alone, with no buffer;
  - four ways for a client to make the compositor panic (a Duration subtraction, overflow on client coordinates, an unwrapped dispatch, an unvalidated scale); a commit flood that spins the screen backend;
  - the control socket's limits (descriptors, pictures in flight, its path and permissions).
  - As on the earlier services, the two harnesses found different things: the first the frame and protocol faults, the second the ways in.
  - The coordinator's rulings sent to the compositor's agent: grabs only for a mapped root with a recent input serial of that client;
  - layer-shell only behind a development flag until the shell's processes can be told apart;
  - a new window still takes the focus (activation tokens are a later stage, written in the security notes) but needs a real buffer; cursor surfaces bounded;
  - every panic fixed and the check built with overflow checks on. The default compositor of the session does not become ours before these are on main (agreed with the base system's coordinator).
- 2026-12-19T03:35Z Both reviews read (20 + 18 findings).
  - Failing checks committed first (d02f78cd): 17 steps fail before any fix, reproducing correctness 1, 2, 5, 6, 7, 8 (maximize and decoration), 9, 11, 13, 14 and security 1 (a client with no focus took the keyboard with a popup grab at serial 0).
  - Smithay at the pin does not check popup grab serials or focus (PopupManager::grab_popup only checks the popup tree).
- 2026-12-19T03:51Z Committed on kit/t239 (not pushed yet): popup grab rule (938eb2d0), panics (ee567f90), frames always come back (a29ce12a), protocol faults (1547a10d), input from the screen backend (b0a5d7b8), control socket limits (29fb4dae).
  - Headless check, both renderers: 89 steps pass, 0 fail (17 failed before the fixes).
  - Finding 15 is not real for us: spec 34 (sections 3 and 5, items 3 and 5) gives the unset of WAYLAND_DISPLAY to the unit's ExecStopPost.
- 2026-12-19T03:55Z Pushed kit/t239 (11 commits, d02f78cd..2f5c1b25, all signed). Headless check, both renderers, checked profile: 93 steps pass, 0 fail. desktop run 50440331036 started.
- 2026-12-19T03:58Z VM (pixman, virtio-gpu, 1280x800): restart to READY=1 206 ms (first start after boot 337 ms, cold), idle 10 s 0 frames 0.0 % CPU, RSS 45 MB alone and 52 MB with the canvas;
  - scrolling the canvas 4.5 s: 151 frames, 33.5 fps, 1.6 % CPU, median 0.24 ms a frame (before: 142 frames, 2.4 %, 0.28 ms).
  - A popup menu in the canvas opens and closes with Escape; no grab refused in the log. Stop: unit inactive, result success, no wayland socket left.
  - VM stopped.
- 2026-12-19T03:58Z desktop run 50440331036 on kit/t239 (2f5c1b25): green in 2m32s; build with the checked profile 63 s, clippy 24 s, headless check both renderers 31 s.
- 2026-12-19T04:04Z Coordinator's tightening: a popup grab also needs the client to have the keyboard or pointer now, and a client's input serials are dropped when the keyboard moves to another client.
  - New headless steps (real clicks and keys through a test-only control command, headless and ROUGE_COMPOSITOR_TEST_INPUT=1 only) failed first (B's old serial took the grab, A lost the keyboard), now pass;
  - 103 steps pass on both renderers.
- 2026-12-19T04:09Z desktop run 50441185113 on kit/t239 head 7855b7ae: green.
- 2026-12-19T04:13Z Landed on main as d29227e7 (13 files; the workflow 'desktop' green on main, run 50441711678; the branch's run 50441185113 read).
  - The coordinator read the popup grab fix and asked for one tightening before landing (a grab needs the input now, not a serial from up to sixteen events ago), which is in with its check.
  - 37 of 38 findings real; the one not real is the display variable after a stop, which spec 34 gives to the unit.
  - About fifteen fixes rest on reading the library, not on a test (the screen backend's above all): they are listed in the task's log and the README, and the first run on real hardware is where they are tried.
- 2026-12-19T04:13Z checked: Both reviews run and read by the coordinator; each finding judged real or not, with the reason.
- 2026-12-19T04:13Z checked: The real ones fixed and on main, with checks.
- 2026-12-19T04:13Z done

## Result

Two outside harnesses read the compositor's first stage: 20 findings of correctness and 18 of security, 37 real or partly real, fixed on main (d29227e7) with the check for each written first where a headless run can hold it (17 steps failing before, 93 passing after, with overflow checks on).

The worst were between apps: a popup grab that gave any client the keyboard and the clipboard, and layer-shell open to every client.

Left open on purpose and written in the README: focus on map until activation tokens, unbounded object counts, and the fixes of the screen backend that only real hardware can try.
