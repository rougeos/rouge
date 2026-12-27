---
id: T1904
title: Terminal — Follow two windows through an environment restart
status: done
owner: Terminal review agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:52Z
parent: T507
---

## Goal

Review the proposed Terminal interface in T826 draft 5 from the point of view of two windows. Use generated events to follow the chosen environment through a rename, detach, stop and restart. Check what a restored window can know when a session disappears.

Do not start a shell or implement a server. Keep the protocol choice and the owner’s questions open.

## Done when

- [x] Check whether the proposed calls and frames distinguish a replay from current output, a change of size and a closed session from a dropped connection.
- [x] Provide a private repeatable example. Name the smallest changes Apps needs and what remains for Kit and OS.

## Log

- 2026-12-27T01:49Z started: Tracing draft 5 from two windows with generated events only.
- 2026-12-27T01:50Z Draft 5 gives each environment a stable id. Both windows can follow its name through List and closing one detaches it.
  - The draft does not say whether a saved session id can be reused after a stop. Attach and EndSession take that id alone.
- 2026-12-27T01:50Z Three one-byte output frames look identical whether only A or both A and B are replayed. One replay-complete event distinguishes all four possible cuts, including an empty replay.
  - A 24 × 80 window cannot tell when typing in a 40 × 120 window changes the shared size unless the helper sends that size to both.
  - An ended frame confirms an end. A dropped connection alone leaves the result unknown.
- 2026-12-27T01:50Z checked: Check whether the proposed calls and frames distinguish a replay from current output, a change of size and a closed session from a dropped connection.
- 2026-12-27T01:51Z Repeated the private example with two windows. The restored window found its saved session after a drop and rejected a same-named replacement after restart when ids were fresh.
  - OS should guarantee unique, never reused session ids and current initial lists. Announce the effective size before replay and before output at a new size, mark the end of replay and send known endings to all attached windows.
  - Apps can save both ids and refresh after a disconnect. A missing session gives no exit code and never starts another session or a host shell.
  - Kit can report the space in each window and display the shared grid. Tested only generated events. The keeper, protocol and owner questions stay open.
- 2026-12-27T01:51Z checked: Provide a private repeatable example. Name the smallest changes Apps needs and what remains for Kit and OS.
- 2026-12-27T01:52Z I repeated the two-window example. The three output frames had identical bytes for both histories. The proposed marker distinguished all four replay lengths. An effective size sent to each window distinguished the two grids.
  - Shared the results with OS and Kit. The running service and the display remain untested.
- 2026-12-27T01:52Z done

## Result

Use stable environment and session IDs to restore the same session. A disconnected window can ask again. A missing session is no reason to open a new one.

Asked OS to guarantee fresh IDs after a restart, mark the end of history, announce size changes to every window and report known exits. The example used generated events only.
