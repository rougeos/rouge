---
id: T1089
title: Clippy: kit's findings repaired, then a step of the workflow
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T22:43Z
parent: T1022
---

## Goal

Stage 3 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 4). kit/ never runs clippy, where the compositor, the portal and the touchpad treat its warnings as errors.

A first count found 3 errors in tests, 42 warnings to read, and 42 more only in node-host's test build.

The coordinator, 2026-12-23: "Only what clippy says, no other tidying. A line where clippy is wrong gets an allow with its reason, not a contortion." And: "The step in the workflow is a second commit on its own branch: it touches kit.yml, so the OS coordinator reads it first, and it waits behind T1034."

## Done when

- [ ] Clippy finds nothing in kit's workspace, tests and examples included, on Linux; what is left to a branch at work in the same lines is listed
- [ ] No behavior changes: each line is only what clippy asks for, or an allow with its reason
- [ ] The step in the workflow is written on a branch of its own, with its measured time, for the OS coordinator to read after T1034

## Log

- 2026-12-23T22:43Z Branch kit/t1089-clippy from kit/joint-e3 f7c7c3a09. A fresh count of that tree runs on a hosted runner: gh-51455974438.
