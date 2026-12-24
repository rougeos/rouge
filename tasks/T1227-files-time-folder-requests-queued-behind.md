---
id: T1227
title: Files — Time folder requests queued behind a large directory
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:38Z
parent: T1214
---

## Goal

Kit waits 500 ms for the app to name a window. T1214 held a request artificially past that point. Measure the time to an actual Files answer when a small folder is requested just after a large folder.

Use generated data and the current reviewed Files launch code in scratch. Distinguish local opening, time in the queue and the answer. The native compositor and any change to its timeout remain with Kit.

## Done when

- [ ] Compare single and paired requests to small and large directories before and after caching. Check the window and final folder, record counts and times and identify any artificial delays.
- [ ] Report whether the fallback is reachable in the measured workload. Quantify the delay by stage, name the limiting step and keep a repeatable bounded case, without changing product behavior.

## Log

- 2026-12-24T04:38Z started
