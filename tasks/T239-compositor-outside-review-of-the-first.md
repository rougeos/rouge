---
id: T239
title: Compositor: outside review of the first stage before it enters an image
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-19
updated: 2026-12-19T03:29Z
---

## Goal

Before our compositor (desktop/compositor/, T236) enters an image: a review by two outside harnesses, one reading for correctness and one for security, as the working rules ask for anything that every local process can reach. The compositor is the boundary between apps: what one client can learn about or do to another, what a hostile client can do to the compositor (requests out of order, huge sizes, floods, a client that never reads), the control socket, the session's side (environment, notify socket, files in the runtime folder). The material is sent with the project's names replaced and nothing but the crate's sources. Findings that are real become fixes on a branch, each with a check where one can hold it.

## Done when

- [ ] Both reviews run and read by the coordinator; each finding judged real or not, with the reason.
- [ ] The real ones fixed and on main, with checks.

## Log

- 2026-12-19T03:21Z Started: the crate's sources (2,878 lines) copied to a neutral scratch folder with the project's names replaced and a self-contained brief; two outside harnesses reading it, one for correctness and one for security, each with its input closed. Their output is read by the coordinator when they end (a wait of 40 minutes at most).
- 2026-12-19T03:21Z started
- 2026-12-19T03:25Z The first outside review is back (read by the coordinator): twenty findings of correctness, ranked, each with its trigger and smallest fix: among them a failed render that leaves the desktop without a next frame, a lost page-flip completion that blocks every later frame, rendering queued without waiting for its synchronization point, a window that unmaps and stays recorded as mapped, presentation feedback collected a frame late, a closed popup left on screen on an idle desktop, repeated maximize or decoration requests left without the configure the protocol requires, the first click on a new window under a still pointer lost, a touchpad scroll that never sends its stop, and two faults in the control socket's queue. It read every source and the library's code at the pin, and said it did not do the security reading (not worked around; the second harness has that reading, still running; its first attempt ended without reading anything and was started again with the sources in the prompt). The compositor's agent judges each finding against the code and fixes the real ones, with a headless check wherever one can hold it.
- 2026-12-19T03:26Z Started: branch kit/t239 from main a8b0d254. Plan: a scripted Wayland client for the headless check, then each finding: failing check first, fix, check passes.
- 2026-12-19T03:29Z The second outside review is back (read by the coordinator; it needed the sources in the prompt, its first attempt read nothing): eighteen findings from the security reading. The ones that matter most: a popup grab is granted to any client with any serial, even one with no mapped window, which gives it the keyboard and the clipboard; layer-shell is offered to every client, so any app can cover the screen; a window maps and takes the focus from a geometry alone, with no buffer; four ways for a client to make the compositor panic (a Duration subtraction, overflow on client coordinates, an unwrapped dispatch, an unvalidated scale); a commit flood that spins the screen backend; the control socket's limits (descriptors, pictures in flight, its path and permissions). As on the earlier services, the two harnesses found different things: the first the frame and protocol faults, the second the ways in. The coordinator's rulings sent to the compositor's agent: grabs only for a mapped root with a recent input serial of that client; layer-shell only behind a development flag until the shell's processes can be told apart; a new window still takes the focus (activation tokens are a later stage, written in the security notes) but needs a real buffer; cursor surfaces bounded; every panic fixed and the check built with overflow checks on. The default compositor of the session does not become ours before these are on main (agreed with the base system's coordinator).
