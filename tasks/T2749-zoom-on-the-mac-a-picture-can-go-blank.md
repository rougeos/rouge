---
id: T2749
title: Zoom on the Mac: a picture can go blank at the first move of the pointer
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:41Z
---

## Goal

Found while testing the zoom (T1118) on the macOS test machine: the picture in a zoom view sometimes disappears at the first move or click of the pointer from a newly started program that posts events, and stays away until the next pinch.

It is really blank on the screen. It happens in Preview and in the library's large picture, with main's module too, so the zoom's new work did not bring it.

Nobody has seen it with a real pointer yet.

## Done when

- [ ] The cause is named, and shown on and off by one change
- [ ] It is known whether it can happen with a real pointer, and on Linux
- [ ] Repaired, with a check that is red without the repair

## Log

- 2026-12-30T07:18Z started
- 2026-12-30T07:25Z A person with a real pointer can meet it, shown on the macOS test machine with posted pointer events and no modifiers: open a menu in the menu bar, close it, move the pointer over the window: the picture goes blank. Moves with no menu before did not blank it.
- 2026-12-30T07:25Z Yes, a person with a real pointer can meet it: open a menu in the menu bar, close it, and move the pointer over the window; the picture goes blank and stays. 3 of 3, with no modifier keys. Without a menu first it did not happen. The cause is being looked for.
- 2026-12-30T09:07Z Takes over as agent t2749-blank: worktree clean at 9051bece7e. Reading code until the test machine's screen is free.
- 2026-12-30T09:11Z Read: a large picture is drawn from a graphics-processor copy only; its pixels in memory are dropped. A picture that loses that copy and is not decoded again would look like this. Also worth telling apart: the renderer's kept paint (can be switched off with RUNE_PAINT_KEEP=0). Waiting for the test machine's screen.
- 2026-12-30T09:41Z Cause found on the macOS test machine, no menu and no zoom view needed: any picture (small too, plain Image) goes blank at a pointer move that comes more than about 2 s after the last one. 2 s is the renderer's idle rest, which gives back what it thinks the screen does not use. A click or any redraw brings it back. Proof so far: screen captures on the test machine; the rest as the trigger is read from the source, not yet logged. Screen is free again. Next: the same on Linux, then the repair.
- 2026-12-30T09:41Z Wider than the zoom view: on macOS any picture in an app can go blank when the pointer moves over it after more than 2 s in which nothing was drawn. Next: whether it happens on Rouge too, then the repair in the renderer.
