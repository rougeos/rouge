---
id: T1438
title: Files — Locate the first useful folder listing in the installed startup check
status: in-progress
owner: Files startup agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:18Z
parent: T117
---

## Goal

The installed x86_64 check in T1423 reported a pending state. The Kit window checks on the same revision report correct rows. Establish what each observation means and how to measure activation to the first populated frame.

Use the existing recordings, the sources at the tested revision and a small local reproduction if needed. Keep the trial off the owner’s display.

## Done when

- [ ] Identify whether pending refers to rendering, folder contents or the timing sample. Trace the two measurements to their source. Do not infer a delay from a name alone.
- [ ] Report the earliest available evidence for correct rows, the missing observation and a minimal way to collect it. Keep the existing design, thresholds and image unchanged.

## Log

- 2026-12-24T12:18Z started
