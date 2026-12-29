---
id: T2523
title: A picture of an entry is taken only once the entry's own pictures are there
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-29
updated: 2026-12-29T03:03Z
---

## Goal

The snapshot tool takes an entry's picture as soon as the window rests. It does not see that the entry still draws pictures of its own (`renderPicture`), which come a moment later.

So the framework's run can keep "Painting…" for the window frame's pieces, and a blank page for "Six accents, on what carries them". No line goes red for it, and whoever compares such pictures compares nothing.

Found in T1530, while every entry was drawn before and after (gh-52420094337). The coordinator asked for this task on 2026-12-29: "an entry whose pictures are not there by the end is a red line with its name, not a blank picture. For the 70th."

## Done when

- [ ] The snapshot waits for the pictures that an entry draws itself, in light and in dark, and takes no longer for an entry that draws none
- [ ] An entry whose pictures are not there by the end is a red line with its name, not a blank picture
- [ ] The window frame's pieces and the six accents are whole in every picture of the framework's run, seen by drawing them several times

## Log

- 2026-12-29T03:02Z started: Begun. Plan: renderPicture counts the pictures that are due (until who asked has them); the snapshot's own page tells the count, the tool waits for none, and an entry whose pictures fail or do not come in 10 s is a FAIL line with its name.
- 2026-12-29T03:03Z The change is on kit/t2523-entry-pictures (43871c0244), from kit/joint-69. A small count in the framework says how many pictures are due until who asked has done what they do with them; the snapshot's page tells it, the tool waits for none.
  - A picture that fails or does not come in 10 s makes the entry a FAIL line with its name, and snapshots.sh passes that name on (it said only which command had ended).
  - Seen here: the count's four tests green, two of them red once the count ends before the asker went on. A hosted job runs the canvas's checks, the window frame's pieces and the six accents five times against a slow drawing, three faults and the cost.
