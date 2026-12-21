---
id: T357
title: Compositor: a popup grab right after a press on a new window is sometimes dismissed at once on GLES
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T16:03Z
---

## Goal

A check of our compositor fails about one run in thirty on the GPU renderer, and the cause may be in the compositor.

The stuck step's S1 on GLES, 'a client holding a popup grab that stops answering: its popup dismissed', failed three times in the desktop workflow's 88 runs since 2026-12-19 (50765731606's first attempt, 50773801342, 50800272469), with 'ok done 1': the popup is dismissed within 300 ms of opening, before the client is made unresponsive.

The check does a roundtrip before taking the click's serial, so it is not a count read too early (T355 fixed those). The compositor agent's guess, not verified: the compositor refuses the grab after a click on a window that has only just opened, under GLES.

## Done when

- [ ] The cause, with evidence: the compositor's log and the protocol's messages around a failing start, reproduced or read from the three failed runs
- [ ] If the compositor refuses a grab it should grant (a press on a window just opened): the fix, with a check that fails without it on both renderers
- [ ] If it is the check: the check fixed the way T355's were

## Log

- 2026-12-21T16:00Z started
- 2026-12-21T16:03Z Branch kit/t357-popup-grab from origin/main db4fd941.
  - The three failed runs' saved check logs are the check's output only; the compositor's own log is not kept, so they show no refusal line. In all three, S1 is the first check of the stuck step's 'review' compositor, a fresh one: the first window, a click, then the popup with the click's serial.
  - Commit d7852809 (pushed with [skip ci]) adds:
  - a debug line per popup grab, granted or refused, with what it was judged on (target rouge_compositor::popup_grab): the serial and whose input it was, the keyboard's and the pointer's focus and grabs, the client's answering, and the window's state;
  - info lines for the two refusals that were silent (the popup manager's, and a stuck client's new popup), and debug lines for the other dismissals;
  - in the check, S1 prints the compositor's lines from the moment of its popup when it fails.
  - Reproducing on the remote machine: run 20261221-160326-43db, the stuck step on GLES 40 times, 4 at a time.
