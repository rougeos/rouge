---
id: T1447
title: Files transfers on the installed system
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:38Z
parent: T797
---

## Goal

Compare the current Files transfer queue and speed meter with ordinary generated copies in a private arm64 guest. Use the reviewed Files sources on main and the installed Kit interface. Work independently of the design in T797.

## Done when

- [ ] Record progress events, sampled speeds, simultaneous copies, an ordinary same-volume move and final results. Confirm every completed destination and the expected source disposition. Report measurements separately from any assumptions about slow volumes.
- [ ] Keep generated files and processes private, the trial short and the guest stopped afterwards. No user files, windows, synthetic input or new grants. If an interface is missing, report the precise gap.

## Log

- 2026-12-24T12:38Z started
