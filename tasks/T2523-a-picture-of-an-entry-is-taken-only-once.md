---
id: T2523
title: A picture of an entry is taken only once the entry's own pictures are there
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
---

## Goal

The snapshot tool takes an entry's picture as soon as the window rests. It does not see that the entry still draws pictures of its own (`renderPicture`), which come a moment later.

So the framework's run can keep "Painting…" for the window frame's pieces, and a blank page for "Six accents, on what carries them". No line goes red for it, and whoever compares such pictures compares nothing.

Found in T1530, while every entry was drawn before and after (gh-52420094337). The coordinator asked for this task on 2026-12-29: "an entry whose pictures are not there by the end is a red line with its name, not a blank picture. For the 70th."

## Done when

- [x] The snapshot waits for the pictures that an entry draws itself, in light and in dark, and takes no longer for an entry that draws none
- [x] An entry whose pictures are not there by the end is a red line with its name, not a blank picture
- [x] The window frame's pieces and the six accents are whole in every picture of the framework's run, seen by drawing them several times

## Log

- 2026-12-29T03:02Z started: Begun. Plan: renderPicture counts the pictures that are due (until who asked has them); the snapshot's own page tells the count, the tool waits for none, and an entry whose pictures fail or do not come in 10 s is a FAIL line with its name.
- 2026-12-29T03:03Z The change is on kit/t2523-entry-pictures (43871c0244), from kit/joint-69. A small count in the framework says how many pictures are due until who asked has done what they do with them; the snapshot's page tells it, the tool waits for none.
  - A picture that fails or does not come in 10 s makes the entry a FAIL line with its name, and snapshots.sh passes that name on (it said only which command had ended).
  - Seen here: the count's four tests green, two of them red once the count ends before the asker went on. A hosted job runs the canvas's checks, the window frame's pieces and the six accents five times against a slow drawing, three faults and the cost.
- 2026-12-29T03:26Z First job read (gh-52437950678, arm64).
  - Good: the window frame's pieces and the six accents, drawn five times at 1x and 2x, are the same byte for byte as a drawing that was given four seconds (28 of 28 each time). Without the wait 19 of the 28 differ. No entry of the components or the apps turned red (165 and 459).
  - Not good: my own two checks were red in the tree as it is, because the tool ended with an error there and wrote no index. In a fault's run the same three entries went through. The cause is not known; the check did not print what the tool said, and does now.
  - Not good: it cost 23 ms an entry (305 to 329 ms), against this task's first item. The tree was read twice more for each entry. The wait now looks in the tree that is read after each picture anyway.
  - Next job: the same, with the canvas's checks five times over.
- 2026-12-29T04:18Z Second job read (gh-52440943332, arm64). The session stood still from 03:35Z to 04:15Z.
  - An entry that draws no picture costs nothing now: 165 entries at 312, 310, 310 ms each with the base's tool and at 311, 312, 311 ms with this one, in turns.
  - The real entries are whole again: 28 of 28 pictures the same as the slow drawing, five times. Without the wait 20 differ.
  - The canvas's checks were green three times of five. Twice the tool ended with an error after the entry that asks for pictures without end, and wrote no index. My job cut off the error's text, so the cause is still not known.
  - What I expect: the press for the next entry is refused while the page keeps changing, and the page changed with each picture. It now says only whether pictures are due (a7ce37631a). The next job runs both pages ten times in turns and prints the whole error.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T06:08Z In the desktop's 70th build (kit/joint-70). Nothing is asked of its author; it waits for that build's whole runs.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-30T05:39Z checked: The snapshot waits for the pictures that an entry draws itself, in light and in dark, and takes no longer for an entry that draws none
- 2026-12-30T05:39Z checked: An entry whose pictures are not there by the end is a red line with its name, not a blank picture
- 2026-12-30T05:39Z checked: The window frame's pieces and the six accents are whole in every picture of the framework's run, seen by drawing them several times
- 2026-12-30T05:39Z done

## Result

A picture of an entry waits for the entry's own pictures, and one whose pictures never come is a red line with its name. On main; read by the coordinator in main's own green runs 52678060022 (kit) and 52671021395 (desktop), both processor types.
