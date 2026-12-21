---
id: T040
title: Switch: a press from Space shows on the thumb
status: done
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T06:15Z
parent: T006
---

## Goal

A press from the keyboard (Space held) does not show the pressed thumb, because the renderer reports pointer presses only.

Needs a small renderer change; then the switch, the checkbox and the radio show a keyboard press as they show a pointer press.

## Done when

- [x] Space held shows the pressed thumb, checked on drawn frames.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:26Z started
- 2026-12-17T02:20Z Renderer change written on the fork's head 6e3aa6d15 (a clone in the build machine): Space held on a focused control reports on_pressing_change true on key down and false on key up or when the window loses the keyboard, beside the pointer's press observer;
  - activation stays on key down. Kit side: test/spacepress.py compares, on drawn frames, the switch thumb, checkbox box and radio circle held by Space against a pointer press of the same state.
  - Renderer unit tests are not compiled (standing rule); type check running.
- 2026-12-17T05:06Z Interrupted: the Mac was offline for about two and a half hours;
  - the first full run against the renderer commit 5dffac10a stopped at the start of the behaviour suite (the font files were missing in its separate source copy).
  - Renderer type check passed (cargo check -p rune). Rerunning the full components behaviour suite.
- 2026-12-17T05:13Z First full run against renderer 5dffac10a: 294 pass, 3 fail, all three the new Space checks.
  - Two causes: the check read colours only from frames drawn inside the hold (a press held still draws none), and the backend lost the press on a rebuild: Space turns the switch on at key down, the app redraws it while the key is held, and group_press built the new thumb at rest.
  - Fixed both (group_press remembers which groups are pressed; the check reads the colour on screen). Rerunning the full suite.
- 2026-12-17T05:23Z Second run: Space now shows the press, the same colour as a pointer press (thumb 230, box and circle accent-active), but the press did not end on release: a key release at rest is handled without a frame, so the queued false waited for the next input.
  - Renderer fix: a Space release that ends a held press asks for a frame (physical.rs).
  - Renderer commit amended to 3a2fffb8a (on 6e3aa6d15, unpushed, in a build-machine clone); type-checked through the addon build. Rerunning the full suite.
- 2026-12-17T05:34Z Third run: the press still did not end. The test's virtual keyboard gives Space a code of its own, so a release matched on the Space code never ended it.
  - Renderer fix: the press ends on the release of the key whose press began it (the held activation key's code) as well as Space's. Commit amended to e99ec3f38; rerunning.
- 2026-12-17T05:50Z Done on my side. Renderer commit e99ec3f38 on 6e3aa6d15 (unpushed, a clone in the build machine; patch file under build/ in my worktree), type-checked through the addon build;
  - its unit tests not compiled (standing rule). Kit commit 4846079 on bbb080e.
  - Full components behaviour suite against the renderer commit: 297 PASS, 0 FAIL, including switch, checkbox and radios-b space-held-shows-press (Space held draws the pointer's pressed colour, rest after).
  - The same suite reports FIXED for the three T009 known settled cases on this renderer.
- 2026-12-17T05:50Z checked: Space held shows the pressed thumb, checked on drawn frames.
- 2026-12-17T06:15Z checked: Checked by the coordinator and on main.
- 2026-12-17T06:15Z done

## Result

On main since 2026-12-17 (c52d592), in the canvas on the Mac after a rebuild (118 entries, no errors in its log).

Checked by the coordinator on Linux on the landed tree:
- npm ci, addon, type check, cargo tests, npm test, the lock file unchanged, components behaviour 409 PASS and 3 FAIL (the template list's glide cases found the list not gliding, T071), tasks behaviour 90 PASS, every picture, restart, switches;
- conformance still running at the time of writing.

switch, checkbox and radio space-held-shows-press pass: the key's pressed color equals the pointer's, and rest after. Renderer commit 247f801a5 on the fork.
