---
id: T1312
title: Files — Run the installed app comparison on the arm64 test image
status: queued
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T07:29Z
parent: T1238
---

## Goal

The arm64 image builds the Files trial from T1240. Only the x86_64 integrity group currently installs it and checks its windows alongside the copy in the image. Apps T1311 traced the inputs. The arm64 test driver offers G1 and G7 but does not yet give the delivery check its second disk.

Please provide a bounded way to run the installed comparison against a disposable arm64 TEST image and its matching app repository. Reuse the existing seven steps and the matching build outputs where possible. This can follow the current pin without delaying it.

## Done when

- [ ] Run the real image and account copies on arm64 with disposable data. Identify the tested run and image. Report each launch, close and reopen, the shared folder observation and separation of saved windows.
- [ ] Record a repeatable route for this comparison and its cost. Keep trial state separate from any existing VM and remove disposable data.
