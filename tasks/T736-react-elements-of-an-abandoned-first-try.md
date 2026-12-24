---
id: T736
title: React: elements of an abandoned first try are never given back
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:00Z
---

## Goal

Found while repairing T733: when a Suspense boundary waits the first time it is shown, React gives up its first try and starts again. The elements our renderer made for that first try are never given back.

Measured: 42 nodes each time for a panel of 20 rows. An app that stays running without a window (Files, the shell pieces) collects them, and its clean-up at rest never comes, since something always seems to be in use.

Not known yet: whether other abandoned renders (an interrupted transition, an error caught by a boundary) leave elements behind the same way.

## Done when

- [x] The cause is named: which elements React abandons without telling the renderer, in which cases (Suspense at first showing, an interrupted transition, a caught error), each with a count
- [x] Abandoned elements are given back by an event or at the next commit, with no timer; a test counts the nodes after 50 such cases and finds none left, and fails without the repair
- [x] The clean-up at rest of an app without a window comes after such a case

## Log

- 2026-12-23T11:27Z started
- 2026-12-23T11:50Z The cause, counted before any repair (test/abandoned.test.mjs, 50 times each, a panel of 20 rows and a picture).
  - React makes elements while it renders, and never tells the renderer when it gives a render up. We register each element and send it to the host as it is made, so it stays on both sides.
  - Left after 50, here and in the host alike: a boundary that waits at its first showing 1,100; a transition that waits and is replaced 1,100; a transition interrupted by a press 1,100; an error that a boundary catches 2,250 (React tries twice).
  - Pictures' bytes stay too: 49 to 98 of them.
  - Plan: an element is made known only when React commits it, so what is given up was never sent. No timer.
- 2026-12-23T12:09Z Repaired on kit/t736-abandoned-elements. An element is registered and sent when a commit first places it, or hides it; until then only React holds it. No timer.
  - After 50 of each case nothing is left, here or in the host, and no picture's bytes; without the repair 1,100 to 2,250 elements stay per case.
  - The collection at rest comes after a window in which a boundary waited (new case in release.test.mjs; it fails without the repair).
  - What the host is told is the same: 1,200 random updates on the old and the new code gave the same tree at every step, and the same operations wherever nothing was given up.
  - Cost: the commit takes 0.8 to 1.3 ms for 5,000 new elements, the whole update no longer than before (6.8 against 6.7 ms).
  - forget.test.mjs waits for the count it expects, not 30 ms by the clock.
  - Type check and the package's suite pass (88 of 88). A loaded series is running.
- 2026-12-23T12:16Z Waiting since 12:09Z for the machine's slot for short jobs (build/locks/light): the loaded series is queued behind another agent's job. Everything else is done and pushed.
- 2026-12-23T12:21Z checked: The cause is named: which elements React abandons without telling the renderer, in which cases (Suspense at first showing, an interrupted transition, a caught error), each with a count
- 2026-12-23T12:21Z checked: Abandoned elements are given back by an event or at the next commit, with no timer; a test counts the nodes after 50 such cases and finds none left, and fails without the repair
- 2026-12-23T12:21Z checked: The clean-up at rest of an app without a window comes after such a case
- 2026-12-23T12:26Z Ready for landing: b535c9714 on kit/t736-abandoned-elements, main merged in. No workflow run has been made.
  - Under load (4 processors, 16 at a time): abandoned, forget and release each passed 100 of 100. forget failed 46 of 60 on main in that series before.
  - Found beside it, not changed:
  - A removed picture's bytes are dropped with the next batch. An app whose last window has closed sends none, so it keeps them until it opens one.
  - An off-screen picture looks its bytes up by number when it is drawn, on another thread. From reading the code, a drop that comes first would leave the picture blank; not tried.
- 2026-12-23T14:06Z Waiting for joint run 1223r, not on main yet. Nothing is left for me to do here unless the run is red.
  - I read the joint tree's reconciler.ts and it is right: 2,400 random updates, no element that was never sent reached the release of bytes, and no count fell below what is held.
  - A correction to my last entry: an off-screen picture is not left blank by an early drop. Off-screen pictures do not draw image elements yet (docs/pictures.md, Not yet). The bytes kept after the last window closes are T811.
- 2026-12-23T15:00Z done

## Result

On main as 93f8d278a, with T811. Run 51347768497, green on arm64, x86_64 and macOS, read by the coordinator; main equals the tested tree.
