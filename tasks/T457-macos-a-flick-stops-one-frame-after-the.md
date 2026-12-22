---
id: T457
title: macOS: a flick stops one frame after the fingers lift
status: in-progress
owner: scroll agent
area: kit
created: 2026-12-22
updated: 2026-12-22T09:03Z
---

## Goal

The owner, 2026-12-22:

"The scrolling was improved on Linux, and is now terrible on mac."

What the owner's own recording shows (the canvas on the Mac, eleven seconds of scrolling just before the remark): while the fingers are down the list follows them one for one. After each lift, the list glides for one frame, 15 to 19 ms, and stops. In 13 flicks of 1,700 to 10,700 points a second, the list went 30 to 185 points after the lift where macOS's own momentum went 350 to 2,200 in the same 300 ms.

The stop comes when macOS's first momentum event arrives. We run our own glide after the lift and ignore the system's momentum, by design; something now lets that event end our glide.

Find which change did it (the renderer's move to upstream's head, T042, and the scroll distance change, T369, are both in the build the owner runs), fix it where the fault is, and find why the macOS checks did not see it.

## Done when

- [ ] The cause is named: the commit, and what in it ends the glide.
- [ ] A check on macOS that fails before the fix: a lift followed by the system's momentum events, as a trackpad sends them, glides as far as the model says.
- [ ] Fixed; the owner's recording replayed through the fixed build glides after every lift.
- [ ] Checked by the coordinator, on main, and the owner's canvas and Tasks app rebuilt from it.

## Log

- 2026-12-22T09:03Z started
