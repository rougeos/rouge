---
id: T1847
title: Files — Keep a deferred restore while the desktop reports forgotten windows
status: in-progress
owner: Files recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:40Z
parent: T1678
---

## Goal

T1841 keeps a restore offer while Files waits for an earlier folder request. T1807 tried releasing obsolete window records before Files could hold an offer this way. Put the two together privately. A delayed desktop answer must leave the offered window recoverable.

Use generated windows, the signed Files startup code and the private T1807 comparison. Simulate a local release only for the trial. Keep Q540 open and leave installed data, the preview and product code alone.

## Done when

- [ ] Delay the desktop answer across a pending Open, a restore offer and a failed folder lookup. Check when the offer arrives before the query begins as well as during it. Compare a successful Open, a reused placement and a closed temporary window.
- [ ] Read the resulting records independently. Include a control that would lose the offer, report the limits of the comparison and give a replay.

## Log

- 2026-12-26T23:40Z started
