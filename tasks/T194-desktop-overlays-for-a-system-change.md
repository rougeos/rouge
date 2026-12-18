---
id: T194
title: Desktop: overlays for a system change (volume, brightness and the like)
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:58Z
---

## Goal

The owner, 2026-12-18: "To add to what we'll need: - UI for all the status bar controls. - UI for overlays (audio change, brightness change, etc)." This task is the second item: the overlay the desktop shows when a system value is changed from the keyboard or a device (the sound's volume and mute, the screen's and the keyboard's brightness, the microphone's mute, an output device that changed, caps lock, a disc ejected), drawn by the shell above every window, full screen apps included, and never taking the focus.

## Done when

- [ ] The list of overlays and one design for all of them (where on the screen, the size, the material, how long it stays, how it updates while a key repeats; no entrance animation unless the owner asks), compared with macOS's old centered square and its newer small one, shown in a canvas entry for the owner to choose
- [ ] The chosen design built as a shell piece with made-up values in the canvas's desktop prototype; it never takes the focus or a click; what it needs from the base system listed for the OS coordinator

## Log

- 2026-12-18T11:11Z assigned: kit coordinator
- 2026-12-18T12:13Z assigned: overlays agent
- 2026-12-18T12:14Z Given to an agent, first item: a canvas entry with candidate overlay designs and made-up values, for the owner to choose. Branch kit/t194.
- 2026-12-18T12:15Z started
- 2026-12-18T12:20Z Branch kit/t194: SystemOverlay (apps/prototypes/desktop/systemOverlay.tsx) in three boxes, two canvas entries (systemOverlay.canvas.tsx: the screen with four candidates and ten changes, and every change over a bright and a dark wallpaper), and a behaviour check in the prototypes part (overlay_checks). Running tsc and the structure test on the remote machine.
- 2026-12-18T12:22Z Remote checks at 643bdbde: tsc and the structure test pass; both entries snapshot with no error; the overlay check passes (8 PASS: each box a status, live-polite, named with its value, nothing focusable or exposed inside, Tab skips it, a press takes nothing). Unmarked push made for the workflow run.
- 2026-12-18T12:41Z First workflow run 50294452632 (4e6290e1) passed on arm64; its pictures showed both entries cut at 1,096 pt (a snapshot's window is 1940 by 1100). Notes moved beside the screen, the classic square's cases moved to a third entry; pushed for a new run.
- 2026-12-18T12:58Z Workflow run 50297427707 on 417b78bc passed (arm64: build, unit-pictures, conformance, behaviour-1 with the prototypes part and overlay_checks, behaviour-2). Looked at the three entries' pictures, light and dark, scale 1: all legible over both wallpapers; D's capsule is the faintest against its own bar in dark. Missing icons: a keyboard with a light (keyboard used), a caps lock glyph (arrow-big-up-dash used). First item ready for the coordinator's review; the owner's choice is next.
