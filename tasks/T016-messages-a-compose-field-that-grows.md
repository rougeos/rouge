---
id: T016
title: Messages: a compose field that grows
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T06:30Z
blocked: Waiting on the coordinator: keeping the thread's end in view in the frame the field grows needs the renderer (the field grows inside the renderer before any app commit; a layout callback lands a frame late at best). The renderer's stick_bottom broke opening a conversation (drifts over 4 frames) and two send checks, so it was reverted. Proposed: a small fork change, a scroll view at its end keeps its end when its height changes, for follow_end lists only. Asked which route.
---

## Goal

The compose field is single-line, so a long draft scrolls sideways. Return sends; Shift+Return makes a new line; the thread's end stays in view as the field grows.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T05:51Z started
- 2026-12-17T06:10Z started
- 2026-12-17T06:10Z Rebased the compose-field work onto main (branch t016). The one failing check (end in view as the field grows) came from asking the scroll from a layout callback: those run after the frame is laid out, so the list could only be re-pinned a frame later, and it was not re-pinned at all (offset stayed at the old end). Trying the renderer's stick_bottom scroll for following lists, which pins the end during layout; the room it holds closes on the rows' spring, none for a following list. Messages.tsx touches two lines only: the compose row aligns items to the end (the send button stays on the last line) and the field is a TextArea; the coordinator will be told the lines since the prototypes' layout is held.
- 2026-12-17T06:29Z blocked: Waiting on the coordinator: keeping the thread's end in view in the frame the field grows needs the renderer (the field grows inside the renderer before any app commit; a layout callback lands a frame late at best). The renderer's stick_bottom broke opening a conversation (drifts over 4 frames) and two send checks, so it was reverted. Proposed: a small fork change, a scroll view at its end keeps its end when its height changes, for follow_end lists only. Asked which route.
- 2026-12-17T06:29Z For option (a), from reading the renderer: a scroll view's state follows its end through a layout change only in the Pinned mode (runtime/scroll/offset.rs, target_y and the pinned branch near line 586), which only stick_bottom viewports enter (commit/apply/scan.rs:452). The smallest change is a ScrollSpec field that puts a viewport in Pinned while it is at its end, without stick_bottom's slack and growth following (scan.rs:481-499, virtual keeps and resize_proportion). Not built; waiting for the coordinator's choice.
- 2026-12-17T06:30Z Coordinator chose (a): an opt-in ScrollSpec field set only for follow_end lists, the end kept in the same layout pass. Starting it on the fork's patched head.
