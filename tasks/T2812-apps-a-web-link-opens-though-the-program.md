---
id: T2812
title: Apps: a web link opens though the program that asked for it has ended
status: in-progress
owner: t-link-caller
area: os
created: 2026-12-30
updated: 2026-12-30T23:58Z
parent: T2055
---

## Goal

Pressing Log in in Affinity did nothing (owner, on the test PC, 2026-12-30).

The app does ask for the page. The runtime's xdg-open sends the request and ends at once; the portal's front end then closes the request it has just handed to the desktop, 0.4 ms later, and the answer is 2 (ended). Seen on the bus.

It comes from our own change: the desktop is asked about every link. Every sandboxed app that opens links with xdg-open is likely hit, Windows programs among them.

## Done when

- [ ] An app in a sandbox that opens a web link with xdg-open right after a press gets the browser's window in front, though xdg-open ends at once
- [ ] Without a press in that app nothing opens, as before, and a caller that stays can still close its request
- [ ] A check on the image holds it, seen red without the repair
- [ ] Both outside harnesses have read it before it merges

## Log

- 2026-12-30T20:45Z started
- 2026-12-30T20:46Z Repair written in the portal patch: the request for a web link goes on when its caller has left; image rows added. Next: the source checks and a hosted trial on a virtual machine.
- 2026-12-30T21:11Z Branch base/link-caller. Hosted virtual machine trial: with the repair all 36 rows of the web link check hold; with the image's own front end the rows for a program that ends at once are red. Not yet: a full base run of the branch, and the two outside readings (prompt prepared).
- 2026-12-30T21:11Z Coordinator: the repair is read and accepted. In the trial a link opens after a press though the program that asked has ended, and without a press nothing opens (36 of 36 checks; without the repair 30 of 36). Both outside readings are under way, and the built image is tested next.
- 2026-12-30T23:53Z Both outside readings' judged points are in: a link's request ends for certain when it is closed. A hosted trial with waits put in by hand is red without each change and green with it. The image run with the web link check (52845696837) is still building.
- 2026-12-30T23:58Z Coordinator: accepted and in image 34, whose full run has started. A link opens after a press though the program that asked has ended; closing a request ends it for certain. Both outside readings are judged, and the last one found nothing.
