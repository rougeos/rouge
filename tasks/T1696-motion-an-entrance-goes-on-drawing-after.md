---
id: T1696
title: Motion: an entrance goes on drawing after it has ended
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:54Z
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
