---
id: T2317
title: Several people: what is said when memory runs out, an administrator's sign-out, and the trial on real screens
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T04:31Z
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
- 2026-12-29T02:31Z The first run of the step stopped in my own check (gh-52432953946): four of its new lines pass, then it found nothing told. Most likely the question's program was ended there, as the check has it looked at every 0.15 s and it answered only once the screen had opened. It answers as the opening begins now, and has 1.2 s. Started again; the planted faults were not reached.
  - Units (666), clippy and the rest of the step were green on both renderers.
- 2026-12-29T02:36Z The question over the compositor is green (gh-52432969428, arm64): 31 of 31 in memory-guarded and memory-question. The other person's apps are "Other People's Apps, Only they can quit them, 3.2 GB", with one Force Quit in the whole question, that of one's own app.
  - Running: the same check over a compositor that passes the other's apps on by name, to see it fail (gh-52434344225); and the step with its six faults (gh-52433759567).
- 2026-12-29T02:51Z The step paused on 0878247f7e (gh-52433759567, arm64): green without faults. 666 unit tests, clippy both ways, 49 of 49 on pixman with the nine new lines, 40 of 40 on gles. The step takes 42 s on pixman, 46 are written down for it.
  - Of six planted faults five are caught by a new line: seen behind the lock, told behind the lock, others by name, others alone ask, a press as it comes.
  - The sixth, that a picture is waited for behind the other's desktop, changed nothing: by reading, the compositor stops that waiting in two places, and the fault took away one. Running with both taken away (gh-52436354129).
  - The question's own check: caught over a compositor that passes the other's apps on by name (gh-52434344225).
- 2026-12-29T02:56Z The memory part is handed in: kit/t2317-memory-behind 337590b247, base kit/joint-68 33659f6c09, clean into e05f1e9e4f. Checks and pages, no product code.
  - With both places taken away the last fault is caught too (gh-52436354129): the question's program is ended behind the other's desktop, and the new line is red.
  - The head differs from the one that ran (0878247f7e) by one number, the step's measured time.
  - Not shown: two real sessions and the base's guard. That is the image check of piece 8, and it waits for pausing to be switched on (T1622). So no item of this task is ticked.
- 2026-12-29T02:58Z The memory part is read whole by the coordinator and joined into the desktop's 69th build. The product did it right already; what is new are nine checks with two people signed in, and seven faults, each seen red. Left: the check on an image, an administrator's sign-out (T2307) and real screens.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
