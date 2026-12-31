---
id: T2749
title: Zoom on the Mac: a picture can go blank at the first move of the pointer
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

Found while testing the zoom (T1118) on the macOS test machine: the picture in a zoom view sometimes disappears at the first move or click of the pointer from a newly started program that posts events, and stays away until the next pinch.

It is really blank on the screen. It happens in Preview and in the library's large picture, with main's module too, so the zoom's new work did not bring it.

Nobody has seen it with a real pointer yet.

## Done when

- [x] The cause is named, and shown on and off by one change
- [x] It is known whether it can happen with a real pointer, and on Linux
- [x] Repaired, with a check that is red without the repair

## Log

- 2026-12-30T07:18Z started
- 2026-12-30T07:25Z A person with a real pointer can meet it, shown on the macOS test machine with posted pointer events and no modifiers: open a menu in the menu bar, close it, move the pointer over the window: the picture goes blank. Moves with no menu before did not blank it.
- 2026-12-30T07:25Z Yes, a person with a real pointer can meet it: open a menu in the menu bar, close it, and move the pointer over the window; the picture goes blank and stays. 3 of 3, with no modifier keys. Without a menu first it did not happen. The cause is being looked for.
- 2026-12-30T09:07Z Takes over as agent t2749-blank: worktree clean at 9051bece7e. Reading code until the test machine's screen is free.
- 2026-12-30T09:11Z Read: a large picture is drawn from a graphics-processor copy only; its pixels in memory are dropped. A picture that loses that copy and is not decoded again would look like this. Also worth telling apart: the renderer's kept paint (can be switched off with RUNE_PAINT_KEEP=0). Waiting for the test machine's screen.
- 2026-12-30T09:41Z Cause found on the macOS test machine, no menu and no zoom view needed: any picture (small too, plain Image) goes blank at a pointer move that comes more than about 2 s after the last one. 2 s is the renderer's idle rest, which gives back what it thinks the screen does not use. A click or any redraw brings it back. Proof so far: screen captures on the test machine; the rest as the trigger is read from the source, not yet logged. Screen is free again. Next: the same on Linux, then the repair.
- 2026-12-30T09:41Z Wider than the zoom view: on macOS any picture in an app can go blank when the pointer moves over it after more than 2 s in which nothing was drawn. Next: whether it happens on Rouge too, then the repair in the renderer.
- 2026-12-30T10:27Z Cause, from a traced renderer on the macOS test machine: in a window with something that scrolls, a frame in which nothing changed (a pointer over bare room) reuses the last frame's drawing without telling the image store that its pictures are still shown; the idle rest (2 s) then frees them, and the next such frame draws without them.
  - Off by one setting of the renderer (RUNE_SPATIAL_NODES=0): picture stays.
  - Since the pin of 2026-12-21 (083ccff0bb), so image 28 has it.
  - A repair is written; being proved on Linux and macOS.
- 2026-12-30T10:28Z Cause proven on macOS: while a window has something that scrolls, the renderer can reuse the last frame, and then does not count that frame's pictures as in use. After about 2 s of rest it frees them, and the next small change under the pointer shows them blank.
  - In the renderer since its version of 2026-12-21, so image 28 on the laptop has the code too. The earlier no for Linux came from a trial without a scrolling element; it is being tried again. The repair is being written, for Build 81.
- 2026-12-30T13:53Z Repair in kit/joint-81 (renderer pin-2026-12-30a). The check rest-pictures is red without it on Linux as shipped (after a scroll and a move), so Linux blanks too; why the GPU painter and moves alone do not is not known. The macOS check passed without the repair as well and is taken out.
- 2026-12-30T14:09Z checked: The cause is named, and shown on and off by one change
- 2026-12-30T14:09Z checked: It is known whether it can happen with a real pointer, and on Linux
- 2026-12-30T14:09Z checked: Repaired, with a check that is red without the repair
- 2026-12-30T14:09Z Head a511b40d2b on kit/t2749-blank (joint-81 merged). Hosted run 52764080700: zoom-pixels three times green, rest-pictures green, zoom view unit tests 30 of 30.
  - Real pointer: seen with pointer events posted by the system on the test machine, not with a hand on a trackpad; same events to the app.
  - The zoom check's red on arm64 (run 52743341765): one frame of the way to Fit, half a point wider than the view. The check's slack was wrong, not the zoom view.
- 2026-12-30T15:33Z done

## Result

On main with the desktop's 81st build (c0b80c9d85). It reaches a computer with image 33.
