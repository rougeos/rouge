---
id: T1525
title: Windows: the second of two windows counted as open while its place still showed the desktop
status: done
owner: t1525-second-window
area: kit
created: 2026-12-25
updated: 2026-12-25T07:51Z
---

## Goal

Red once, on x86_64 only, in the fifteenth build's kit run (51730465945, `answering.two` in behaviour-1). The same check passed on arm64 in that run.

The check opens an app of two windows and reads one point of each before it makes the app hang. Window a was white, as it should be. Window b's point was a dark gray, a little darker than the empty desktop: as if only a shadow lay there. A moment later it was white.

Two readings are possible, and neither is shown:

- The check looks too early: it waits until both windows are known, not until both are drawn.
- A window is on the screen for a moment without its content. No window of ours opens blank (D230), so that would be a fault of the product.

The rest of the check went as it should: both windows were found not answering, and both came back.

## Done when

- [x] It is known, from a run that shows it, what stood on the screen at that place when the window counted as open
- [x] If a window can be on the screen without its content, that is repaired; if only the check looked too early, the check waits for what it means to read
- [x] The check passes 60 times in a row on x86_64, pinned to 2 and to 4 processors, and fails with its fault put back

## Log

- 2026-12-25T06:02Z assigned: t1525-second-window
- 2026-12-25T06:02Z started
- 2026-12-25T06:04Z Read the red log and the code. Guess, to be shown by the job: the headless picture is the last frame composed, and 'mapped' is said before the frame that holds the window is drawn (paced at 60 Hz). b's point would then lie 10 points left of window a, in a's shadow over the desktop. Hosted x86_64 job gh-51736524553: many starts on 2 loaded processors, reading at once.
- 2026-12-25T06:20Z Main's own run (51735010759) has the check green on both processor types, so it is red now and then, and not each time.
- 2026-12-25T06:33Z Shown by gh-51736769789 (x86_64, 2 loaded processors): 682 of 2086 starts read b's point as (38,44,55), the red run's own color. The whole picture then holds window a only: the last frame composed, older than b's map; a later one shows b complete. The check looked too early. Repair in answering.py: the four first readings wait for the ground to be in the picture.
- 2026-12-25T06:37Z The cause is found, and it is the check: \"mapped\" is said before the frame that shows the window is composed, and the check read the picture at once.
  - In 682 of 2,086 starts the picture still held the first window only. The window was never shown empty.
  - The repair is read by the coordinator and in the next joint build (kit/joint-q). Its own proof and run go on.
- 2026-12-25T07:36Z Proof on cc766789a. gh-51744119988 (x86_64, a compositor built to draw 200 ms after 'mapped'): answering.two 60 of 60 on 2 processors and 60 of 60 on 4; the old reading back, 9 of 60 red with the red run's own line; answering.py whole passed. kit run 51743153963: arm64 all green; x86_64 behaviour-1 723 PASS 0 FAIL (answering all PASS). One red, x86_64 behaviour-3, in another check: several.ours.material reads /proc/PID/task/TID/comm of a thread that had ended (several_windows.py threads()).
- 2026-12-25T07:37Z checked: It is known, from a run that shows it, what stood on the screen at that place when the window counted as open
- 2026-12-25T07:37Z checked: If a window can be on the screen without its content, that is repaired; if only the check looked too early, the check waits for what it means to read
- 2026-12-25T07:37Z checked: The check passes 60 times in a row on x86_64, pinned to 2 and to 4 processors, and fails with its fault put back
- 2026-12-25T07:37Z The agent has reported, and its run 51743153963 is read whole by the coordinator. arm64 is green. On x86_64 answering.two passes, and one job is red in another check, behaviour-3: several_windows.py stopped while it read the name of a thread that had just ended. That is a task of its own.
- 2026-12-25T07:51Z checked: It is known, from a run that shows it, what stood on the screen at that place when the window counted as open
- 2026-12-25T07:51Z checked: If a window can be on the screen without its content, that is repaired; if only the check looked too early, the check waits for what it means to read
- 2026-12-25T07:51Z checked: The check passes 60 times in a row on x86_64, pinned to 2 and to 4 processors, and fails with its fault put back
- 2026-12-25T07:51Z done

## Result

On main in 2cb22f8e7: the check reads a window's ground once the window is in the picture; kit run 51744978387 and desktop run 51740838218, read job by job.
The check had looked too early, and no window was shown empty: "mapped" is said before the frame that shows the window. In 682 of 2,086 starts the picture read at once still held the first window alone, in the color of the red run.
With a desktop built to compose that frame late, the old reading failed in 9 of 60 rounds, with the very color of the red run, and the repaired one in none of 120 (job gh-51744119988).
