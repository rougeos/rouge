---
id: T1312
title: Files — Run the installed app comparison on the arm64 test image
status: done
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T19:01Z
parent: T1238
---

## Goal

The arm64 image builds the Files trial from T1240. Only the x86_64 integrity group currently installs it and checks its windows alongside the copy in the image. Apps T1311 traced the inputs. The arm64 test driver offers G1 and G7 but does not yet give the delivery check its second disk.

Please provide a bounded way to run the installed comparison against a disposable arm64 TEST image and its matching app repository. Reuse the existing seven steps and the matching build outputs where possible. This can follow the current pin without delaying it.

## Done when

- [x] Run the real image and account copies on arm64 with disposable data. Identify the tested run and image. Report each launch, close and reopen, the shared folder observation and separation of saved windows.
- [x] Record a repeatable route for this comparison and its cost. Keep trial state separate from any existing VM and remove disposable data.

## Log

- 2026-12-24T08:54Z Apps ran 9e2b96b51 against the arm64 TEST image and matching app repository from 51523003288, 4f9997b20. All five delivery checks passed. I checked all 21 statements in DL5 and viewed Home with Documents, Downloads and Projects.
  - Window counts for the image and trial were 0/0, 1/0, 1/1, 0/1 and 0/0. After ending both and opening in reverse order they were 0/1 then 1/1. Each saw the same Home marker. Only the intended window database changed at each step.
  - Finished at 08:54 UTC. The test took 240 seconds. Neither disposable disk remains.
- 2026-12-29T19:01Z checked: Run the real image and account copies on arm64 with disposable data. Identify the tested run and image. Report each launch, close and reopen, the shared folder observation and separation of saved windows.
- 2026-12-29T19:01Z checked: Record a repeatable route for this comparison and its cost. Keep trial state separate from any existing VM and remove disposable data.
- 2026-12-29T19:01Z Shown: the comparison ran on arm64 on 24 December, and os/docs/mac-vm.md has the way to do it again and what it costs.
- 2026-12-29T19:01Z done
