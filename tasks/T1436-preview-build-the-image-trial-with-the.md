---
id: T1436
title: Preview — Build the image trial with the viewer and Kit from the same release
status: in-progress
owner: Preview packaging agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:13Z
parent: T103
---

## Goal

T1422 found that the placement change in the newer viewer requires a newer Kit even though their interface numbers agree. The public branch still includes the previous viewer. Check whether the T1417 entry, package metadata and temporary trial icon alone can accompany that unmodified viewer on the existing TEST revision.

## Done when

- [ ] Use the exact viewer and Kit from 076c9059f and only the three T1417 packaging additions. Compare both with current main. Verify strict checks and reproducibility of the two target packages. Keep all changes in the disposable trial.
- [ ] Give OS and Kit the input list, extension branch, launch requirements and remaining limits. Do not install, alter window policy, register a handler, open a window or change a design.

## Log

- 2026-12-24T12:13Z started
- 2026-12-24T12:13Z The viewer, full Kit tree and CLI at 076c9059f match main at 6186ac364b exactly. The delivery element on that main revision still names 6dd6c9db3, so this trial keeps the TEST job record and its 0f501fc3e image recipe explicit.
