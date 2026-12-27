---
id: T1891
title: Files — Stop retaining thumbnail retries for rows that left the screen
status: in-progress
owner: Files pictures agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:21Z
parent: T1884
---

## Goal

T1884 showed one stalled refresh retaining a closed listing through every old scroll request. Limit pending callbacks to the refresh and current readers. Keep two shared decoder slots and a single retry for each surviving row. Preserve changes to listing identity and Quick Look’s ownership of published images.

Make a small correction in the existing Files cache and queue. No design change.

## Done when

- [ ] Supply a focused code change against main. Show the growing waits on the parent, their removal when rows leave or the queue closes, and success for another reader. Check replacement, abort, cache shutdown and type safety.
- [ ] Review the regression tests and the signed change, check the integrated Files suites on both Linux targets and match the landed files.

## Log

- 2026-12-27T01:21Z started
