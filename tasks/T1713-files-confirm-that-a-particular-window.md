---
id: T1713
title: Files — Confirm that a particular window presented a change
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T1709
---

## Goal

T1041 asks Files to report shown only after the intended window presents the selected item. T1710 can use the current notification for a single browser. T1709 needs to identify which of two browsers presented it.

In one React commit, window A selects and reveals the measured item while B updates a thumbnail. B can draw first while A is covered. The current batch callback can then resolve with a sequence and time although A has not drawn. The Kit example opens its second window after the reply.

The shared batch behavior is useful for callers timing the first change. Identify or supply a way to await the particular window without waiting for all windows.

## Done when

- [x] Use two windows changed in the same batch. Check both draw orders, including the non-target drawing while the target is covered. Only the requested window can confirm presentation.
- [x] Explain what happens on a dropped frame, expiry, close and replacement. A lost window or an unrelated draw must not confirm the selection. Give Apps a small supported example and preserve the ordinary first-window notification.

## Log

- 2026-12-26T15:37Z Read in the source: a batch's word goes with the first window drawn that the batch changed, so another window can answer for the one that was meant. Nothing asks for one window today.
  - Planned for the thirtieth build: a word for one window by its id, answered by that window's own frame alone, and answered with no once the window closes. The ordinary word stays as it is.
- 2026-12-26T15:38Z Agreed with Apps: the wait belongs to the window that has the id at the commit, so one that takes the id later never answers it. It can be given up by a signal, and leaves nothing waiting.
- 2026-12-26T16:03Z started
- 2026-12-26T16:03Z Built on kit/t1713-presented-in: `presentedIn(windowId, { signal })` answers `{ isShown }`.
  - Tried with real windows, one wholly under the other, so that the order is chosen (gh-51971072057, arm64, twice):
  - Whichever of the two is covered waits, and answers once it is seen; the other answers at once. Both ways round.
  - One that closes while covered, and one whose caller gives up, are answered with no.
  - With a planted fault, an answer from any frame, three of the four checks fail.
  - Nine more checks run without a window: the question goes in the change's own batch, and a later window of the same id never answers.
  - Left: the generated list of the interface, x86_64 and our own desktop, which the build's whole runs cover.
- 2026-12-26T16:03Z checked: Use two windows changed in the same batch. Check both draw orders, including the non-target drawing while the target is covered. Only the requested window can confirm presentation.
- 2026-12-26T16:03Z checked: Explain what happens on a dropped frame, expiry, close and replacement. A lost window or an unrelated draw must not confirm the selection. Give Apps a small supported example and preserve the ordinary first-window notification.
- 2026-12-26T16:13Z The generated list of the interface is right now: it is what the code makes (gh-51972672770). The one number that I had put in by hand was one too high. In the twenty-ninth build, whose whole runs have started.
- 2026-12-26T16:30Z The whole runs found one line that the linter refuses (host.rs: a value that is only read as the object goes). Repaired, with no change in what it does; the linter is clean on the whole tree and the several-windows part is green (gh-51974920806). The second round of whole runs is on kit/joint-gg-6.
- 2026-12-26T16:56Z done

## Result

On main in 8b0799f57. An app asks whether one of its windows has shown a change, and only that window's own drawing answers. A window that is covered, closed or gone answers that it was not shown. Whole runs: kit 51975667918 and desktop 51973559755, both processor types and macOS, no failure.
