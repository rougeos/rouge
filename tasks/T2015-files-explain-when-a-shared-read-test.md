---
id: T2015
title: Files — Explain when a shared read test misses a folder notification
status: queued
owner: Files test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:03Z
parent: T1978
---

## Goal

The shared folder read test reported a missing name on the Mac after three seconds. Check what happens when the watcher misses the deadline, and make a stale listing distinguishable from a missing event. Keep the cache and product behavior unchanged.

## Done when

- [ ] Exercise real and delayed or missing notifications in a private copy. Keep the real watch, three-second deadline and stale-result assertions. On a timeout release the held read and report a clear failure.
- [ ] Review the patch, exercise the complete folder cache file and give Kit the result for its combined run.
- [ ] Verify the combined checks on both Linux targets and the Mac, and the change on main.
