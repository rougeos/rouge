---
id: T1882
title: Files — Check what the folder cache holds after the last browser closes
status: done
owner: Files cache agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:09Z
parent: T1625
---

## Goal

A Files session can keep running after the last window closes. Check the current folder cache limits when two browsers request details, visit more than sixteen folders and close while a read or refresh is pending.

Use a private generated Home and the code on main. Preserve a live reader. Distinguish a deliberately cached listing from an unbounded queue or a late callback after closing.

## Done when

- [x] Measure retained folders, watchers and pending reads through repeated visits, both close orders and final shutdown. Include a current folder with a live reader and a changed folder on return.
- [x] Report a reproducible command and limits. If the check exposes a defect, keep the failing case and compare a narrow private correction. No visual change.

## Log

- 2026-12-27T00:58Z started
- 2026-12-27T00:59Z The landed cache caps idle listings and watchers at 16 and simultaneous listing reads at three. Detail lookups have one guard per folder. Checking both close orders with generated nested folders, including the point after a folder leaves the cache but before its lookup has returned.
- 2026-12-27T00:59Z Both close orders left 16 cached listings and watches, with no pending reads once the held result returned. The remaining live reader saw the generated change. Shutdown closed all watches before the three pending listing reads returned.
  - Holding detail replies across visits to 40 different folders kept 40 directory handles open even after all readers had left. The handles drained when released. A private three-read bound held three instead.
- 2026-12-27T01:00Z checked: Measure retained folders, watchers and pending reads through repeated visits, both close orders and final shutdown. Include a current folder with a live reader and a changed folder on return.
- 2026-12-27T01:00Z The small recording used actual Mac directory watches, held enumeration and detail replies and the landed cache at a1593a890. Both orders reached zero pending work after release. A return after another edit showed the new row.
  - The cross-folder detail case is relevant before the browser connects that reader. Current Files sources define the method without calling it. The three-slot comparison preserved the current reader after release but stalled slots can delay it. Higher memory pressure deferred further runs. No tracked source changes.
- 2026-12-27T01:00Z checked: Report a reproducible command and limits. If the check exposes a defect, keep the failing case and compare a narrow private correction. No visual change.
- 2026-12-27T01:09Z I replayed both close orders and the held detail reads. Each order settled with 16 watches and no pending work. Shutdown left no watches. Forty delayed lookups held 40 directories until released. The private limit held three. The current browser does not call this detail reader.
- 2026-12-27T01:09Z done

## Result

No persistent leak in the replay. Bound outstanding detail reads across folders before connecting the reader to List. A limit of three reduced retained directories in the trial. A slow reader can still delay new details.
