---
id: T2282
title: Files — Withdraw an old safe removal notice when the same reader opens again
status: queued
owner: apps-disk-notice
area: apps
created: 2026-12-28
updated: 2026-12-28T02:25Z
parent: T2031
---

## Goal

Try Kit’s disk interface from T2035 in a private Files example. A reader can keep its power after a successful eject. A person can open the same volume again before the earlier result arrives, or after one window has already shown it. Never tell them it is safe to unplug on that earlier success.

## Done when

- [ ] Use the public Kit state and numbered outcomes, two readers and generated disks to compare late success, another eject, an unavailable reading and a replacement with the same name.
- [ ] Show when a genuine current success can be shown, how to retire it and how to preserve a failed write warning. Report the exact interface used and separate simulated results from an installed check.
