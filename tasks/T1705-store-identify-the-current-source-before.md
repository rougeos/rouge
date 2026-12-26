---
id: T1705
title: Store — Identify the current source before showing a saved index
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:24Z
parent: T1697
---

## Goal

T1697 kept obsolete search results out of view by using a simulated source revision. Check what the installed service and Kit already provide. Determine what a fresh Store process can know while offline, after disabling a source or after replacing it with another of the same name.

Use existing code and generated examples only. Check the effect on a search, a selected page, icons and an install. Keep real source changes and the service interface with their owners.

## Done when

- [x] Trace the source from the service to the Store. Separate durable identity, a new local catalog, the enabled state, a change signal and the current offer. State what survives a restart.
- [x] Use one small example to show what can change without being detected, or demonstrate that the current fields suffice. Check both before and after a restart and preserve unaffected results.
- [x] Identify the smallest missing capability if needed and route it through the coordinator. No privileged changes or new data format.

## Log

- 2026-12-26T15:17Z started: Tracing source identity, local catalog changes and service signals before applying saved Store results. Using generated examples only.
- 2026-12-26T15:20Z List reads local image definitions and account remotes. The answer includes the source name, enabled state, default branch and catalog path plus a timestamp in whole seconds.
  - Watch covers jobs and update settings. Only the caller following Refresh sees its changed flag. Neither reply provides a lasting source or catalog revision. Checking the effect on search, icons and actions with generated replies.
- 2026-12-26T15:20Z checked: Trace the source from the service to the Store. Separate durable identity, a new local catalog, the enabled state, a change signal and the current offer. State what survives a restart.
- 2026-12-26T15:21Z The generated Store controller trial kept a result, selected details, icons and an available Install action across four unchanged Watch replies after an outside disable. A local reread withdrew them, retired the captured action before another request, and recovered the second source.
  - A second process read the replacement offline. A simulated cache keyed by every List field returned the earlier listing for the identical answer. Only the fixtures supplied rows and icons. No actual service requests.
- 2026-12-26T15:21Z checked: Use one small example to show what can change without being detected, or demonstrate that the current fields suffice. Check both before and after a restart and preserve unaffected results.
- 2026-12-26T15:22Z checked: Identify the smallest missing capability if needed and route it through the coordinator. No privileged changes or new data format.
- 2026-12-26T15:23Z The disabled restart read the other source only. During an explicit reread the current controller briefly clears all rows and loads that other source again. All 11 generated image handles were released. Two replays matched.
  - Sent the coordinator the OS need for current local source identity across restarts, a distinct catalog revision and a way to observe changes or detect a gap, with Kit delivery and Store filtering. The installation monitor is a hint only. No service, schema or product changes.
- 2026-12-26T15:24Z Coordinator replay matched all three generated runs. The controller withdrew the disabled source on reread, but the unchanged source temporarily lost its rows. Asked OS for an offline continuity and change check on T1707.
- 2026-12-26T15:24Z done

## Result

The same name, path and last check time can describe different catalogs. After a simulated external disable the app still offered Install until a local reread. A fresh offline read omitted the disabled source. No installation was attempted.
T1707 tracks the missing information from the system. Keep results from unaffected sources available when that information reaches the Store.
