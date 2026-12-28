---
id: T2448
title: Canvas: the first picture of an entry with an open popover catches its entrance
status: in-progress
owner: t2413-popup-check
area: kit
created: 2026-12-28
updated: 2026-12-28T20:39Z
---

## Goal

The canvas's `snapshot` takes a picture only once the entry is at rest.

Today the first of an entry's two pictures can be taken while a popover comes in: the card is then all but invisible. A picture check that reads it judges a screen nobody sees, and a person who looks at it takes it for a fault.

Seen on 2026-12-28 with the dock's entries "A folder in the dock" (T774), at scale 2 on a hosted arm64 machine:
- in both runs that were compared, the entries "one file", "four files" and "forty files" were caught; "nothing in it" and "one that cannot be read" were not;
- it is always the first picture. With light first, light was caught (gh-52337396221); with dark first, dark was (gh-52343730794). The second one was whole each time;
- whether the canvas called them "still moving" is not known: my job kept its log only for a run that failed.

What I read in the code, not proven: `settle` in `kit/packages/canvas/node/snapshot.mjs` asks for `idle` once, and that is answered in the gap before the entrance begins, as the card with pictures is laid out a little later than its entry.

## Done when

- [ ] The cause is known by a trial, not by reading
- [ ] Both pictures of the three entries are whole in three runs in a row, with either look first
- [ ] The fault is put back and a check goes red

## Log

- 2026-12-28T18:23Z reworded the goal; it was:
  - The canvas's `snapshot` takes a picture only once the entry is at rest.
  - Today the first of an entry's two pictures can be taken while a popover comes in: the card is then all but invisible. A picture check that reads it judges a screen nobody sees, and a person who looks at it takes it for a fault.
  - Seen on 2026-12-28 with the dock's entries "A folder in the dock" (T774), at scale 2 on a hosted arm64 machine:
  - in both runs that were compared, the entries "one file", "four files" and "forty files" were caught; "nothing in it" and "one that cannot be read" were not;
  - it is always the first picture. With light first, light was caught (gh-52337396221); with dark first, dark was (gh-52343730794). The second one was whole each time;
  - the log did not say "still moving" for them.
  - What I read in the code, not proven: `settle` in `kit/packages/canvas/node/snapshot.mjs` asks for `idle` once, and that is answered in the gap before the entrance begins, as the card with pictures is laid out a little later than its entry.
- 2026-12-28T18:40Z assigned: t2413-popup-check
- 2026-12-28T18:43Z started
- 2026-12-28T18:43Z Trial with the log kept started on a hosted arm64 runner: the dock's folder entries at scale 2, three runs, with the window's frame count, the card's drawn state and what is not at rest read around each picture, and each picture compared with one taken a second later.
- 2026-12-28T18:55Z Cause seen by a trial (gh-52361596068): a window's idle answers while the app has not yet answered the size event it was sent (events and batches 1,0 or 0,1 as it answers), so the dock's bar, drawn only to its measured width, is not there yet; the picture taken then catches the card's entrance. With an idle that waits for every event, all five entries' pictures were whole in both orders. Since T444 idle waited for the input's events alone. Fix committed on kit/t2448-snapshot-rest with a check (canvas.late-entry); it is being run, green and with the fault back.
- 2026-12-28T19:24Z First fix run (gh-52362930047): canvas.late-entry green, red with the fault back; five of the six forms of the dock's pictures faint again with the fault. Not enough by itself: of 60 first pictures with the fix, one (four files, light) was still faint. Likely the renderer said idle before an answer was applied (read in the code, not proven). The window's idle now asks twice, a frame apart, as the shell surface's does; being measured over 8 runs, with a delay put in between the two looks.
- 2026-12-28T19:47Z Measured over 8 runs of the dock's entries (gh-52368019561): one read, with 30 ms put in before the second look: 16 of 16 first pictures of one file and four files not whole; two reads, the same delay: none. Without the delay one read gave 1 faint in 8, two reads 1 faint (the first run after a build). That last one is being looked for in 120 runs (gh-52371806695).
- 2026-12-28T20:02Z The rest of the cause seen (gh-52371806695, 4 of 60 fresh runs faint): the app's JavaScript answers a ping while a size event is still held for its next turn (reconciler.ts, merged events), so idle reads nothing outstanding before the bar is drawn to its width. Repaired in the client (a ping behind a held event is answered after its commit), with a Node test seen red before the repair. Committed on kit/t2448-snapshot-rest (63b1ed77cc); being measured over 100 fresh runs (gh-52374626265).
- 2026-12-28T20:26Z With the client's repair: 0 faint in 100 fresh runs (40 of them under load), six runs of the five entries alike, canvas.late-entry red with the idle repair undone (gh-52374626265). One read with 30 ms put in showed no faint picture either, so the second read is taken out again (a6ce1d45d7). Verifying that head with light and with dark first (gh-52378795933), and the whole kit run has been started by the push.
- 2026-12-28T20:39Z Not done: with one read, one picture of 60 in the final run was still faint (forty files, light, second of three runs, gh-52378795933), a middle entry, not the first. 110 fresh first pictures were whole. Comparing one read with two over 40 runs of all five entries each.
