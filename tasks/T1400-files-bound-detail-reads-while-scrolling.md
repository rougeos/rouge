---
id: T1400
title: Files — Bound detail reads while scrolling past a slow folder
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:38Z
parent: T1391
---

## Goal

The T1399 trial held twelve file replies while the person scrolled through twelve disjoint groups. Each group kept a separate folder handle. All closed when the replies arrived, but the amount of work still running depended on the number of scrolls.

Keep outstanding work bounded while switching rows in one folder. A new group should get its details after an earlier group leaves. A closed window needs no more reads.

## Done when

- [ ] Repeat the held-response trial through rapid scroll, return, a changed listing, no remaining readers and a second window. Check the maximum number of active reads and handles, delivery of the current result and no publication after departure.
- [ ] Review the change against T1391. Verify that first names wait for no extra reads, run both Linux targets and compare with main.
