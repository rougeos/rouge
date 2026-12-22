---
id: T480
title: Renderer: a debug build does not compile since the port (two fields missing in the verify code)
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-22
updated: 2026-12-22T13:25Z
---

## Goal

A debug build of the framework does not compile, on main since the renderer was moved forward on 2026-12-22 (found by the autocorrect agent while merging main, T343).

The renderer's own verify code, which is compiled only with debug assertions, destructures a struct without two fields that one of our fork's commits added (a soft clip's inset and bands). Release builds, which CI, the image and the Mac's canvas all use, are not affected, which is why nothing went red.

Measured by the agent on the remote machine: a debug check of the native module fails on main's pin and passes on the pin before the port; in the fork, the commit that added the fields fails and its parent passes.

Who it hurts: anyone who compiles the framework without the release profile, and any check we add that does.

## Done when

- [ ] The fix as a patch for the fork under kit/patches/rune/proposed/, with its note: the two fields named in the verify code's pattern and compared as its other fields are (not skipped with ..), and a debug check of the renderer's crate passing with it on the remote machine.
- [ ] A guard so that it cannot come back unseen: the cheapest step that compiles the verify code (a debug check of the one crate, or of the native module), in the kit workflow, with its measured time; if it costs more than about two minutes, say so before adding it.
- [ ] Pushed to the fork by the coordinator on top of its head, tagged; main's pin moved to it by a branch whose full run is read. It goes after the held input (T444) has landed, since the fork's head already holds that commit.

## Log

- 2026-12-22T13:25Z started
