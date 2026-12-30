---
id: T2413
title: Compositor's check: a popup too tall for its room, looked at before it is drawn
status: in-progress
owner: t2413-popup-check
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
parent: T418
---

## Goal

On main at the 62nd build the arm64 run of the compositor's checks was red by one line: at a scale of 1.25 with the graphics painter, a popup that is kept on the screen from its top was in its right place, and the pixel there still showed what lies behind it.

The same code was green on its branch, and at every other scale in the same run (desktop run 52317363487, part 5; line "popup kept").

Either the check looks a moment too early, or a popup's first picture can come late. The second would be seen by a person.

## Done when

- [ ] The cause is known: the check looks too early, or a popup's first picture can come late
- [x] The line held in 20 rounds of the step at 1.25x, and is still seen red with the popup put off the screen

## Log

- 2026-12-28T15:28Z assigned: t2413-popup-check
- 2026-12-28T15:28Z started
- 2026-12-28T15:30Z Read: the check reads the picture right after the popup's answer, and a picture is the last frame drawn, which may wait up to a refresh. The check now waits until no frame is due (caught_up), head 4701906b7. Measuring it, 20 rounds and two faults in hosted job gh-52326528674 (arm64).
- 2026-12-28T15:53Z gh-52326528674: with the fix the line held 20 of 20 at 1.25x gles; not keeping the popup on the screen is caught. My offscreen fault did nothing (the probe sets no window geometry), and in 500 popups the early look was never reproduced. gh-52330539078 puts a right offscreen fault back and runs the old look until it goes red, with the frames' times at the red.
- 2026-12-28T16:36Z gh-52336181271 (arm64, gles). Screen at 10 Hz from before the tall popup, so that its frame waits for the refresh:
  - old look: red 5 of 5 at all four scales, with the CI run's own words at 1.25x (told -237, the top -237.6 away, pixel (41, 46, 59));
  - with the wait: green 5 of 5.
  - A window drawn without its tall popup, told where it is: popup kept red at all four scales.
  - Not seen: that this is what happened in run 52317363487. At 60 Hz the old look never went red (264 rounds of 1x and 1.25x, and 500 popups looked at at once), and I do not know what would have drawn a frame just before that commit.
  - Seen too: a shown popup was in the first frame after its commit every time (500), within 4.6 ms of the app's answer.
- 2026-12-28T16:36Z checked: The line held in 20 rounds of the step at 1.25x, and is still seen red with the popup put off the screen
- 2026-12-28T16:37Z Kit coordinator: accepted. In the 64th build. The cause of the first red stays open: if 'popup kept' is red again with this in, the task is opened again.
- 2026-12-28T17:17Z On main with the 64th build (642944739). Left: whether a popup's first picture can come late. It is opened again if the line is red once more.
