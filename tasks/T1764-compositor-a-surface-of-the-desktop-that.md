---
id: T1764
title: Compositor: a surface of the desktop that hides is told no size
status: done
owner: t1731-edge
area: kit
created: 2026-12-26
updated: 2026-12-26T21:05Z
---

## Goal

The desktop's own surfaces (the bar, a banner, a column) may take their picture away and show again later with the same surface.

Today the compositor answers the commit that takes the picture away with a size, half the screen each way, which the protocol does not ask for. A program that hides and shows again at once could take that size for the answer to its new showing, and draw too small or too large.

It was found on 2026-12-26 in the work on the desktop's edge (T1731), and was there before. The goal first said that the next showing gets no answer at all. That was measured and is not so: the next showing is told its size, and shows.

Nothing of ours meets it today: the framework ends such a surface when it hides, and makes a new one when it shows.

## Done when

- [x] A surface of the desktop that took its picture away and starts again at the same size is told its size and shows, as it does today
- [x] The commit that takes the picture away is answered with nothing
- [x] A check seen red without the repair, on both painters, and the launcher's surface unchanged
- [x] Read by the coordinator and on main, after a whole run on both processor types

## Log

- 2026-12-26T19:27Z started
- 2026-12-26T19:30Z Read before the repair. The cause is not quite what the goal says, and the wording came from my own report on T1731.
  - True by the code: the commit that takes the picture away is answered, with half the size of the screen, as the surface has asked for nothing any more.
  - Probably false: that the next showing at the same size gets no answer. A size that is asked for is always answered (T1185). What I saw then was a program cut off for a protocol error of the check itself (a height of 0 with no anchors).
  - Measured now, on the code as it is, with a check of both: gh-51997361383.
  - The surfaces of the framework: none meets it. The renderer ends its layer surface as it hides and makes a new one as it shows, and attaches no empty picture anywhere; the backend never asks to hide, only to close.
- 2026-12-26T19:35Z reworded the title; it was: Compositor: a surface of the desktop that hides and comes back at the same size is answered
- 2026-12-26T19:35Z reworded the goal; it was:
  - The desktop's own surfaces (the bar, a banner, a column) may take their picture away and show again later with the same surface.
  - Today the compositor answers the commit that takes the picture away with a size, which it should not. Then the first commit of the next showing gets no answer, as the size is the same as the one just sent. A program that waits for that answer, as the protocol asks, would wait for ever.
  - It was found on 2026-12-26 in the work on the desktop's edge (T1731), and was there before. The launcher's surface is handled apart and does it right.
  - Nothing on the image meets it today, as far as is known. The banners of notifications (T1599, the second step) come and go in just this way, so it is repaired before them.
- 2026-12-26T19:35Z reworded item 1 of 'Done when'; it was: A surface of the desktop that took its picture away and starts again at the same size is answered, as the protocol asks, and shows
- 2026-12-26T19:35Z Measured on the code as it was, gh-51997361383, on both painters: the commit that takes the picture away is told 400x300 on the 800x600 screen; the next showing at the same size is told its size and shows.
  - Repaired: that commit is answered with nothing. A few lines in state.rs; the launcher is not touched. Step edge_ends waits for its size now before it draws again.
  - The branch is kit/t1764-hides at 8c95a0735, on 879117d9d. kit/t1764-comes-back stays as it was, on the older base.
  - Under way, with two faults each: gh-51997970410 (arm64) and gh-51997977402 (x86_64), at dc8145991. The bases differ in step session_ready alone.
- 2026-12-26T19:46Z checked: A surface of the desktop that took its picture away and starts again at the same size is told its size and shows, as it does today
- 2026-12-26T19:46Z checked: The commit that takes the picture away is answered with nothing
- 2026-12-26T19:46Z checked: A check seen red without the repair, on both painters, and the launcher's surface unchanged
- 2026-12-26T19:46Z Ready: kit/t1764-hides at 8c95a0735, on 879117d9d.
  - gh-51997970410 (arm64) and gh-51997977402 (x86_64), the same counts on both and on both painters: launcher PASS 47 lines, edge 43, edge_ends 28, pieces 8; 459 unit tests; clippy clean.
  - Two faults, each red by its one named line, on both painters and both types: the repair taken out, and a hidden surface taken off the map.
  - They ran at dc8145991, on the base before; the two differ in step session_ready alone.
  - No whole run of my own.
- 2026-12-26T19:46Z The coordinator read the change (8c95a0735) and the two jobs' counts: accepted. It goes in with the build after the thirty-first.
  - Left open on purpose: whether an app's popup that hides is answered the same way. It goes through other lines, and nothing of ours does it.
- 2026-12-26T21:05Z checked: Read by the coordinator and on main, after a whole run on both processor types
- 2026-12-26T21:05Z done

## Result

A surface of the desktop that hides is told no size any more, so that a program that shows itself again at once takes nothing for an answer that is none. On main (29a9b5617), after a whole run on both processor types.
