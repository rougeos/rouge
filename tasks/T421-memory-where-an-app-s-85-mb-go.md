---
id: T421
title: Memory: where an app's 85 MB go
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T04:58Z
---

## Goal

Know where an app's memory goes before cutting it.

From the weekly performance review (T389): the first app costs 156 MB, each further one 85 to 89 MB, the Tasks app 146 MB; the JavaScript heap is 7 MB of it. A desktop of five shell pieces and two apps is about 670 MB at that rate before anything is open.

A measurement first: one app's memory by mapping (the JavaScript runtime, the renderer, fonts, the accessibility bridge, the text tables), for an app and for a shell piece, then the cuts it shows, ranked.

## Done when

- [ ] A table of one app's and one shell piece's memory by what holds it, measured on the image's own build, in kit/docs.
- [ ] The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
