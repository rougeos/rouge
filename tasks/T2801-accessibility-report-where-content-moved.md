---
id: T2801
title: Accessibility — Report where content moved when a scroll area has role none
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T18:54Z
parent: T2792
---

## Goal

A person can drag the contents of a scroll area with role none. The accessibility tree still puts the content at its starting position. That can send a tool that uses those coordinates to the wrong row.

In T2792, run 52801140259 on arm64, the scroll area was 300 pt high. A 100 pt upward drag moved the top of the 900 pt document to −100 pt. With short content the drag stretched it to −46.48 pt. The accessibility tree reported 0 pt for both, with touch and with a trackpad. Omitting the role gave the correct positions.

Use the backend sample at b649bc64cb. Compare the offset inherited by the child when the scroll node is present with the one inherited when it is left out. T2792 covers the movement under both inputs.

## Done when

- [ ] On both architectures, compare the displayed position of a child and the position reported to accessibility during a scroll, during stretch and after release. Include a plain scroll area and one with role none.
- [ ] Keep the presentational scroll area out of the accessibility tree while reporting the location of its children correctly. Check nested scroll areas so each offset applies once.

## Log

- 2026-12-30T17:30Z I checked the empty List and Table in arm64 run 52802049103. They moved 60.11 and 59.30 pt, then returned to rest. With role none the tree reported no movement. Without that role it reported 60.1 and 59.3 pt. Turning off stretch kept the List still in both readings.
- 2026-12-30T18:54Z assigned: kit-coordinator
