---
id: T098
title: Scrolling: the lift after a pause, against a native list (the regrab bounce is 0.9 pt short)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:26Z
parent: T080
---

## Goal

Found under T080: in the recorded regrab-bounce trace a native list's stretch grows by about a point right after a lift that follows a pause, and after the second release it drew -7 where ours draws -6.12, 0.38 pt outside the half-point tolerance.

The renderer takes the speed at a lift as zero after 0.1 s without movement; what a native list takes was not established (whole-point offsets, two releases).

The check is marked as a known difference until this is measured.

## Done when

- [ ] What a native list does with a lift after a pause measured on enough releases to state a rule (the macOS test VM, or more of the owner's recordings).
- [ ] Ours matches within the check's half point, or the difference is accepted by the owner with the numbers.
