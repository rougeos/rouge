---
id: T2593
title: The twenty-seventh joint branch: what goes in, and its image
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

The twenty-seventh image of the base brings the desktop's 71st build and what the day's work on the base has ready.

- the desktop's pin, 7fa4482bd6
- the wait helper of the tests (T2587)
- what else is read and green by then: the caller's checks written once (T2528), the services that cannot start (T2574), Flathub's changed key (T2343), the guard's estimate (T1542), the tiny files (T2494), the machine area (T2362, T2449), the names of the development image (T2577)

## Log

- 2026-12-29T11:05Z started
- 2026-12-29T11:44Z The wait helper is merged and the desktop's pin is at its 71st build; sources fetched. Source checks and element resolution next.
- 2026-12-29T12:00Z Source checks pass (one timing test failed once on a busy machine and passed alone) and both architectures resolve. No image built; the hosted run is next.
- 2026-12-29T13:20Z The second full run built everything for ARM. Then a check stopped it: the network service has a new link that the list of allowed paths did not know. Repaired. The next run starts when the Intel build has saved its work, so that nothing is built twice.
- 2026-12-29T13:52Z The third run stopped at the network service's own list of files, which lacked the same link: my mistake, the check has two lists. Repaired and tried on a copy of the service's files; the fourth run has begun, with everything already built.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
