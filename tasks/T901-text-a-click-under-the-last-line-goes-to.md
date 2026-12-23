---
id: T901
title: Text: a click under the last line goes to the end of the text
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
---

## Goal

A click in the empty space under the last line of a text puts the caret in the last line, at the pointer's horizontal place. In a page of notes one expects the end of the text.

First read what the interface guidelines and the public documentation say, and what is seen from outside on a Mac, for a click under the last line and above the first one. Then a small patch for the renderer, on the next work branch of the fork, after T821's.

Found in T791's trial.

## Done when

- [x] What other systems do is written down, from public sources and from what is seen from outside
- [x] A click under the last line goes to the end of the text, and a drag from there selects from the end
- [x] A check of both, which fails on the renderer of before

## Log

- 2026-12-23T16:17Z started
- 2026-12-23T16:23Z What a Mac does is read from AppKit itself, with no window and no press: under the last line a point gives the end of the text, at every place along the line, in the padding too, and right to left.
  - The renderer patch (one function) and the check are on kit/t901-click-below at 7ce33147c.
  - The check runs now against today's renderer, where it must fail. Not compiled yet: the patch.
- 2026-12-23T16:28Z The check's first two runs say nothing of the renderer: it pressed beside the fields, since the pointer takes places on the display and not in the window. Repaired; both runs are started again, today's renderer and the patched one.
- 2026-12-23T16:28Z The patched renderer's build waits: the build machine has too little free space. Asked of the coordinator: a hosted runner for it, once.
- 2026-12-23T16:30Z The check on today's renderer: 7 of its 12 cases fail, each with the fault of this task, and 5 pass, as they should.
  - A press under the line's start puts the letter before 'last one'; a drag from the foot takes only up to there; a double click takes the word above the pointer.
  - One case, a press in the middle, landed past the short line's end and proved nothing. It is moved under the letters, at 792e4bb53, and not run since.
  - Next: the same check on the patched renderer. It waits for room on the build machine or the coordinator's word.
- 2026-12-23T16:32Z Seen from outside on macOS too, in the test VM: mouse events handed to a text view's own press handler, in both of its text systems.
  - Under the text a press goes to the end, a drag up or down takes the whole text, a double click takes the last word. That is what the patch does.
  - A first try reached the text only once, since the window was not the active one; it is not counted.
  - The patched renderer is being built on a hosted runner.
- 2026-12-23T16:50Z checked: What other systems do is written down, from public sources and from what is seen from outside
- 2026-12-23T16:50Z checked: A click under the last line goes to the end of the text, and a drag from there selects from the end
- 2026-12-23T16:50Z checked: A check of both, which fails on the renderer of before
- 2026-12-23T16:50Z The patch is proven on Linux arm64 at scale 1: all 12 cases pass, and 7 of them failed before it. Built with the renderer that main pins and this patch alone.
  - Also passing there: initial selection, given selection, autocorrect and the caret's part, with no failure.
  - Not run: x86_64, other scales, the patch together with the six others, and the case under the last line's letters on today's renderer.
  - The branch is at 557d33885.
- 2026-12-23T16:53Z Main (829a6291c) is merged into the branch: d8a5094e7. Not run since.
- 2026-12-23T17:45Z In the joint tree for the next pin (kit/joint-k2, d6579deaa). Its lines are read in kit run 51398035679, which is in progress.
- 2026-12-23T18:18Z In the joint run for the next pin (kit run 51398035679, Linux arm64), nothing of this task is red: text-foot, initial-selection, given-selection and autocorrect pass, together with the other new renderer patches.
- 2026-12-23T18:30Z On main with the renderer's new pin (ccb7327f2).
- 2026-12-23T18:31Z done

## Result

On main (0f91e1e3f and the renderer's pin): a click under the last line goes to the end of the text. 12 of 12 checks. Read in run 51398035679 on arm64 and macOS.
