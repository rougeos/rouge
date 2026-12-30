---
id: T2756
title: Menu bar: the dots of the desktops fade in and out
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Also, let's fade in/out the dots when they enter/exit."

## Done when

- [ ] The dots fade in as a second desktop comes and out as it goes, one dot more or less fades too, and nothing beside them jumps; with reduced motion as the rest of the bar
- [ ] The owner has seen it

## Log

- 2026-12-30T07:27Z started
- 2026-12-30T07:27Z Built on kit/t2745-pressed: the dots and their row fade with the standard entrance and exit; the room beside them opens and closes on the resize spring. A new check in menubar.py reads the fade; its run is on.
- 2026-12-30T09:55Z The first runs of the fade's check stopped at once: the module was built without the checks' hooks, so the check could not slow the clock. Run again with them.
- 2026-12-30T11:21Z Found while checking: with a resize spring on the dots' room, the clock's width settled over many seconds after it changed, and the check that the minute moves nothing failed. Without that spring it passes. The dots now fade where they are and take their places at once (kit/t2745-pressed, caded88be6).
- 2026-12-30T11:45Z The fade's frames are pictured; the dots fade where they stand. Reduce Motion was not run.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
