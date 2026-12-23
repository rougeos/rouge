---
id: T963
title: Files — Check one Save name before asking to replace a file
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:23Z
parent: T659
---

## Goal

Apply the T960 result inside the nonvisual chooser. With a check supplied, observe the whole destination of one Save name. Hold the same observation through the Replace question. A new name may become occupied and a file asking for replacement may change.

Preserve the public Open selection rules and the no-check trial. Leave the real desktop handoff, UI and the response to replacement in T935, T659 and T929.

## Done when

- [ ] Observe a suggestion once its location is ready. For a typed name coalesce edits or flush the current name on the first Save action before Replace. Reject an invalid name. Keep the caller’s exact folder, name and typed result separate from display labels.
- [ ] Test a changed parent, a newly occupied name, a hidden file, a lost caller and two requests. A late reply or a new listing must never authorize a stale Replace. Only missing can confirm an absent destination. Do not give out an identity or hold a directory while waiting.
- [ ] Review against the Kit handoff and run the relevant tests on both Linux targets before landing. Include cancellation, concurrent Open requests and retained window selections.

## Log

- 2026-12-23T18:23Z started
- 2026-12-23T18:23Z Starting from ea6b8ffc4. Reusing the existing folder stamp and path checks with a separate one-name Save mode. Keep Open membership strict and retain one observation per draft through the Replace question. A changed listing invalidates it without a new automatic read.
