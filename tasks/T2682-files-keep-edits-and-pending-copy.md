---
id: T2682
title: Files — Keep edits and pending copy results protected until they finish
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T01:26Z
parent: T518
---

## Goal

If memory is short the system may ask a windowless app to exit. Files has to be able to say no while any requested change is still in flight (T2680).

Cover ordinary Home edits as well as the copy and move queue. Closing a window must never discard a write. Keep the existing Quit choices working.

Coordinate with Kit on the request to exit only when idle. Keep Files out of automatic shutdown until the installed checks pass.

## Done when

- [ ] Report Rename and New Folder before submitting a write. Keep the report across window closure until the operation settles.
- [ ] Keep one accurate report for overlapping operations, including the last pending transfer result. Test a busy database with and without Finish.
- [ ] With Kit and OS, verify that the installed app refuses to exit during work and accepts a safe exit when idle. Check an overlapping launch on both architectures.
