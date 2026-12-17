---
id: T016
title: Messages: a compose field that grows
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T06:10Z
---

## Goal

The compose field is single-line, so a long draft scrolls sideways. Return sends; Shift+Return makes a new line; the thread's end stays in view as the field grows.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T05:51Z started
- 2026-12-17T06:10Z started
- 2026-12-17T06:10Z Rebased the compose-field work onto main (branch t016). The one failing check (end in view as the field grows) came from asking the scroll from a layout callback: those run after the frame is laid out, so the list could only be re-pinned a frame later, and it was not re-pinned at all (offset stayed at the old end). Trying the renderer's stick_bottom scroll for following lists, which pins the end during layout; the room it holds closes on the rows' spring, none for a following list. Messages.tsx touches two lines only: the compose row aligns items to the end (the send button stays on the last line) and the field is a TextArea; the coordinator will be told the lines since the prototypes' layout is held.
