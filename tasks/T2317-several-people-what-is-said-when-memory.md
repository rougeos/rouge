---
id: T2317
title: Several people: what is said when memory runs out, an administrator's sign-out, and the trial on real screens
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T02:25Z
parent: T1939
---

## Goal

Our halves of pieces 8, 9 and 10 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13. The base has the other halves (T2307 for the sign-out).

- Memory: one line about the other person, and no name of one of their apps.
- An administrator signs somebody else out (D265). Nobody is asked for a password on the other's locked screen. The person who was signed out finds a line about it.
- Real screens: 200 changes on a captured screen, with no console, no black and nothing of a desktop in between.

They come last, after the other pieces of both areas.

## Done when

- [ ] Our half of each piece passes its check in section 13 on an image, and the change on a real screen
- [ ] On main, and the others' pictures switched on in an image for people

## Log

- 2026-12-29T02:22Z started
- 2026-12-29T02:25Z First part, memory: kit/t2317-memory-behind e1bc9c2243, on kit/joint-68 33659f6c09. By reading, nothing had to be built for it: T2487 has the other person's one line, and the compositor (T1485) hides the question behind the lock and behind another session. No check had shown the second.
  - New in the step paused: the desktop of one of two people, in front, behind and in front again, with a guard that names an app of the other's.
  - New in the question's own check: the other's one line, with a size and nothing to press, through the compositor.
  - Running: gh-52432953946 (the step with six planted faults), gh-52432969428 (the question over the compositor).
