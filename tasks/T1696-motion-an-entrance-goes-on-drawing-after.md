---
id: T1696
title: Motion: an entrance goes on drawing after it has ended
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T15:15Z
parent: T1596
---

## Goal

An element that enters with the standard entrance is at its place after 0.25 seconds. The window goes on drawing for at least 0.6 seconds all the same, with and without blur.

Seen on a hosted machine with the software painter, in the measurement of T1596's page (gh-51963270689): 39 or 40 frames for one panel, to the end of the recording. The blur's own layer lasts about 20 frames, as it should. By 1.4 seconds after the press nothing is drawn any more.

Frames that show nothing new cost power, and they take time from the frames that do.

- First find who asks for them: the animation's own end, the presence that waits to remove an element, or something of the page.
- Then look whether it is the same for a notification, a menu and a dialog.

## Done when

- [ ] The cause is known, with the place in the source, and a trial shows it
- [ ] After an entrance or an exit has reached its end, the window draws at most two more frames, with and without blur
- [ ] A check counts the frames after the end and is seen red without the repair

## Log

- 2026-12-26T15:14Z The cause, read in the renderer's source and worked out: an entrance or exit is one progress from 0 to 1, and its spring counts as ended only within 1/100,000 of the end, because the progress may carry any distance. For our spring of 0.25 seconds that is 0.57 seconds, for the exit's 0.2 seconds 0.45; the measurement saw 0.6.
  - With an end within 1/512 it is 0.33 and 0.27 seconds. That is less than half a step of an 8-bit color, and an eighth of a pixel at the edge of a window that grows from 96%.
  - The renderer has a setting for it (rest_within) that our backend does not use yet. To be shown by a trial.
- 2026-12-26T15:14Z assigned: t291-motion-round
- 2026-12-26T15:14Z started
- 2026-12-26T15:15Z Started, on kit/t1696-presence-end from 143e96265.
  - A doubt to settle first: the spring's end within 1/100,000 comes at 0.57 s, which is 34 frames, and T1596's recording had 39 or 40. That recording was 0.65 s long and full to its end, so it does not say when the drawing stopped.
  - The first job measures the times of all frames over 1.6 s, and has controls that tell the spring from anything else: a curve of a fixed length, a spring twice as long, an element with no entrance.
