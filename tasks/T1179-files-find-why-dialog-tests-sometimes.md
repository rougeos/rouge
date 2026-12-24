---
id: T1179
title: Files — Find why dialog tests sometimes wait indefinitely for a listing
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:23Z
parent: T659
---

## Goal

Kit saw two timeouts in eight runs on the combined tree. One stalled while checking a reused request ID during transfer preparation. Another stalled while checking a list of distinct visible files. The same suite had previously stalled for eleven minutes.

Find the point where progress stops, determine whether the application or the fixture is responsible, and correct it before the next shared build. Preserve both assertions and keep the existing time limits.

## Done when

- [ ] Produce a repeatable ordering that explains the stall or capture where both waits stop. Check whether the real window can encounter the same problem.
- [ ] Show that the check now finishes with the problematic ordering and repeat the affected suite. Report times and how many runs completed. Keep the other dialog checks.
- [ ] Review the change, then confirm it on both Linux architectures in the shared tree before landing.

## Log

- 2026-12-24T02:23Z started
