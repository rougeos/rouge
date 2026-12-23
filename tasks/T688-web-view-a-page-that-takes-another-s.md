---
id: T688
title: Web view: a page that takes another's place is told its size
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T10:54Z
---

## Goal

Two pages that take turns in one place, as tabs do, are each drawn at the right size.

Today a web view whose source changes in a box that keeps its size is never told that size. By reading, not run yet: the second page stays blank, or keeps an old size, until the window is resized.

The renderer tells a box its size once for each element name (kit/crates/backend-rune/src/surface.rs, element()). A box kept by name, as pictures now have, would do.

Found by the agent of T642 while fixing the same fault in pictures (T672).

## Done when

- [ ] A check swaps two sources in one box and fails on today's code: the second is drawn at the box's size, with no resize of the window
- [ ] The same for a new element that takes the place and the name of one that just left
- [ ] Landed on main, with both processors read

## Log

- 2026-12-23T09:49Z Started on kit/t688-web-view-size, cut from main at bea912c79. First the check that shows the fault, then the change.
- 2026-12-23T09:50Z started
- 2026-12-23T09:50Z Started on kit/t688-web-view-size, cut from main at bea912c79. First the check that shows the fault, then the change.
- 2026-12-23T09:53Z The check and the fix are written and pushed (d80a2fc17), nothing has run yet. A job runs the check with the fix, then with main's code: 20261223-095255-2a18.
  - Who meets it: each WebView has a surface of its own, so with WebView it takes two views under one test id in one place. A bare surface element meets it whenever its source changes. A new element with no test id has a name of its own and is told, as today.
  - The renderer forgets a name as soon as no element has it, so a page shown after a frame with none in its place is told too. The box kept here is forgotten by the same rule.
  - The check needs a producer with no web engine: one of the checks' own paints a color at the size it is told. It is in the checks' build of the native module only (test-hooks), and the check runs on the GPU painter, the only one that draws surfaces.
  - The size is handed on after the layout, not from inside the view's build: an engine is not called there, and a box that the same change resizes is told once, as it ends up.
- 2026-12-23T10:30Z The check shows the fault on main's code (job 20261223-095255-2a18): 6 FAIL. The other source and the new element are told nothing and stay blank; the first source, back in a box made larger meanwhile, is drawn at its old size.
  - The fix has not run: it did not compile (a parameter hid a function of the same name). Corrected, and a second job is queued: 20261223-103037-1e63.
- 2026-12-23T10:31Z The coordinator started the full run on b8cc34c88 (arm64 and x86_64), which compiles the fix and runs the check with all the others. The queued remote job 20261223-103037-1e63 is stopped, unrun. Nothing is pushed to the branch until the run ends.
- 2026-12-23T10:52Z Hosted run 51310033369 on b8cc34c88, behaviour-4 (arm64): the drawing is right in every case, and two of the check's 16 lines fail: a surface whose box changes in the same step as its source is told the old box first and then the new one (swapped.told-once, back.told-what-changed). The handing on runs before the build's layout. Changing it so that only what the layout did not tell is handed on; the check stays.
- 2026-12-23T10:54Z 96ec8eef6 pushed, main merged; not compiled or run yet. Nothing is handed on any more.
  - What listens for the box is a child over the whole surface, whose name holds the element and the source. A new surface is a new name, so its own first layout tells it, once.
  - A short remote job builds it and runs the check five times, before the next full run.
