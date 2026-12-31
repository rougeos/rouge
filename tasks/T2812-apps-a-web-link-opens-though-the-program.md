---
id: T2812
title: Apps: a web link opens though the program that asked for it has ended
status: in-progress
owner: t-link-caller
area: os
created: 2026-12-30
updated: 2026-12-31T07:09Z
blocked: T2879 (desktop): the browser's window comes to the front. Opening the page itself works since image 34, seen with Affinity on the test PC.
parent: T2055
---

## Goal

Pressing Log in in Affinity did nothing (owner, on the test PC, 2026-12-30).

The app does ask for the page. The runtime's xdg-open sends the request and ends at once; the portal's front end then closes the request it has just handed to the desktop, 0.4 ms later, and the answer is 2 (ended). Seen on the bus.

It comes from our own change: the desktop is asked about every link. Every sandboxed app that opens links with xdg-open is likely hit, Windows programs among them.

## Done when

- [ ] An app in a sandbox that opens a web link with xdg-open right after a press gets the browser's window in front, though xdg-open ends at once
- [x] Without a press in that app nothing opens, as before, and a caller that stays can still close its request
- [x] A check on the image holds it, seen red without the repair
- [x] Both outside harnesses have read it before it merges

## Log

- 2026-12-30T20:45Z started
- 2026-12-30T20:46Z Repair written in the portal patch: the request for a web link goes on when its caller has left; image rows added. Next: the source checks and a hosted trial on a virtual machine.
- 2026-12-30T21:11Z Branch base/link-caller. Hosted virtual machine trial: with the repair all 36 rows of the web link check hold; with the image's own front end the rows for a program that ends at once are red. Not yet: a full base run of the branch, and the two outside readings (prompt prepared).
- 2026-12-30T21:11Z Coordinator: the repair is read and accepted. In the trial a link opens after a press though the program that asked has ended, and without a press nothing opens (36 of 36 checks; without the repair 30 of 36). Both outside readings are under way, and the built image is tested next.
- 2026-12-30T23:53Z Both outside readings' judged points are in: a link's request ends for certain when it is closed. A hosted trial with waits put in by hand is red without each change and green with it. The image run with the web link check (52845696837) is still building.
- 2026-12-30T23:58Z Coordinator: accepted and in image 34, whose full run has started. A link opens after a press though the program that asked has ended; closing a request ends it for certain. Both outside readings are judged, and the last one found nothing.
- 2026-12-31T01:38Z Coordinator: the check on the built image has run. A web link opens after a press though the program that asked has ended, two such programs open one browser, and without a press nothing opens.
  - One row is red: a program that leaves before its request has even been taken. Whether that is a fault or a row that asks too much is being found out. No program is known that leaves so early.
- 2026-12-31T01:39Z G46 on the built image: one row is red, a caller that leaves without waiting for its reply. Looking for the cause on that image in a hosted virtual machine.
- 2026-12-31T02:21Z The red row's cause: a caller that does not wait for its reply is mostly gone before its call reaches the portal, or before the portal can tell who it is, and is refused; 20 of 20 alone on the image. The runtime's xdg-open waits for its reply. The row now asks for what always holds (test code only).
- 2026-12-31T02:21Z Coordinator: the red row is explained. A program that leaves before the system can know who it is gets nothing, and that is right. The program that apps use for links waits for its answer and is not concerned.
  - Only the test changes. It now says what always holds, and also checks that the next link opens.
  - The changed test runs on the built image now. It lands with image 34.
- 2026-12-31T02:51Z The changed rows hold on the built image in a hosted virtual machine (run 52886047190, group G7): web link check 39 of 39, the group's 21 results pass. Left: landing with the image's own run of G7.
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
- 2026-12-31T04:34Z checked: Without a press in that app nothing opens, as before, and a caller that stays can still close its request
- 2026-12-31T04:34Z checked: A check on the image holds it, seen red without the repair
- 2026-12-31T04:34Z checked: Both outside harnesses have read it before it merges
- 2026-12-31T06:14Z blocked: The test PC's sitting with image 34: whether the browser's window comes to the front (Affinity, Log in). The rest is in image 34 and green (G46).
- 2026-12-31T07:01Z Test PC, image 34, Affinity: Log in opens the maker's page in Chromium at once, where nothing happened before. Pressed a second time with the browser open: the page opens again.
  - What is left: the browser's window is visible but behind Affinity, and Affinity keeps the keyboard. Which window comes to the front is the desktop's part, and goes to Kit.
- 2026-12-31T07:09Z blocked: T2879 (desktop): the browser's window comes to the front. Opening the page itself works since image 34, seen with Affinity on the test PC.
