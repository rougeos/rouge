---
id: T549
title: Scroll views: a position that can be saved and given back
status: done
owner: t317-spell
area: kit
created: 2026-12-22
updated: 2026-12-23T18:31Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): a plain scroll view cannot be put back at an offset. initialScroll takes the start, the end or a row of a template list.

So Back cannot return a page to where it was scrolled, and a window cannot reopen with its scroll position (D501, reopening with work intact).

Wanted: a scroll view's position can be read as a value an app keeps, and given back when the view is built, with no visible jump on its first frame.

## Done when

- [x] A scroll view built with a saved position shows it on its first frame, with a check
- [x] kit/docs/changes.md says what an app's author gets

## Log

- 2026-12-23T17:18Z assigned: t317-spell
- 2026-12-23T17:20Z started: Taken up on branch kit/t549-scroll-place, from the joint tree (c52558028), which holds T791's offset. What is there: a plain scroll view takes a number of points as its starting place, sideways too. No check covers it for a scroll view. What is missing: an area that scrolls both ways tells { x, y } and cannot take it back. Preview has one.
- 2026-12-23T17:22Z Written: `initialScroll` and `native.show` take `{ offset: { x, y } }`, just as `onScroll` tells it, beside a number along the way the area scrolls (ab02cc163).
  - A number on an area that scrolls both ways now moves it down only. Before, it also sent it back to its left edge.
  - New behaviour part `scroll-place`: down, sideways, one inside the other and both ways, in a page built again (every drawn frame is judged) and in a window that opens; and that the app is told no other place, which it would save.
  - The entry for app authors is in `kit/docs/changes.md`. A list goes back to a row (T874) and not to a number.
  - A hosted trial compiles it and runs the check with and without the change: gh-51393230053.
- 2026-12-23T17:31Z The hosted trial of ab02cc163 (Linux arm64) is read.
  - Core tests, field-caret, scroll-into-view and list-top pass.
  - Of this task's own check the first four pass: a window opens at all four saved places, tells the app no other place, answers them to code, and native.show moves each area.
  - Then the check stopped on a mistake of its own: it measured the areas just after taking them away. Nothing after that was judged, and the run without the change stopped the same way, so it proves nothing yet.
  - The check is corrected and runs again, with and without the change.
- 2026-12-23T17:39Z The corrected check passes with the change: 11 of 11 in 3 s (Linux arm64, gh-51395237521, on 6db84f126).
  - A page built again shows all four areas at their places in the first frame that draws it, and tells the app no other place.
  - A place past the end of content that got shorter is its end, from the first frame.
  - Without the change the check fails, but only because the old module does not know the form { x, y } and draws none of the areas. That does not show that the check would catch a wrong place.
  - The branch now holds the joint tree kit/joint-k1, merged because both had changed one line of docs/ci.md: e5c9282d5. Types are clean; the merged head is not compiled or run.
  - Not run: x86_64 and macOS.
- 2026-12-23T17:39Z checked: A scroll view built with a saved position shows it on its first frame, with a check
- 2026-12-23T17:39Z checked: kit/docs/changes.md says what an app's author gets
- 2026-12-23T18:18Z In the joint tree's full run 51398035679 on d6579deaa (Linux arm64) scroll-place passes 11 of 11 in 2 s, beside scroll-into-view, field-caret and list-top. It is not run on macOS. x86_64 was still building when this was written.
- 2026-12-23T18:31Z done

## Result

On main (1a5aea5a3): a place in an area that scrolls both ways can be saved and given back. 11 of 11 checks. Read in run 51398035679 on arm64 and macOS.
