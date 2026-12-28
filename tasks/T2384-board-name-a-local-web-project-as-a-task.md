---
id: T2384
title: Board: name a local web project as a task's preview with one command
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T13:59Z
parent: T2375
---

## Goal

Open Page can show a project that runs on this machine: the preview window starts its server and ends it again (T2375).

Today whoever sets that up writes the project's folder by hand into the untracked file `build/preview/targets.json`. The Flatpak work asked for an option of `tools/task preview` that writes it: `--dev-server FOLDER`, and `--route` for the page to open.

It holds nobody up.

## Done when

- [x] One command sets a local project and its route as a task's preview, and the project's path stays out of the task file
- [x] The tool's tests cover it, and `kit/docs/design-rounds.md` says it

## Log

- 2026-12-28T13:30Z kit/t2384-dev-server 79a55e116: tools/task preview ID --page NAME --dev-server FOLDER [--route /path]; the folder stays in build/preview/targets.json. tools/task_test.py: 74 of 74 pass; the preview tests (8) pass again after 7 faults, each seen red. Said in design-rounds.md and specs/14. For kit-coordinator to land; no kit run needed.
- 2026-12-28T13:30Z checked: One command sets a local project and its route as a task's preview, and the project's path stays out of the task file
- 2026-12-28T13:30Z checked: The tool's tests cover it, and `kit/docs/design-rounds.md` says it
- 2026-12-28T13:59Z On main (56157666d). The 74 tests of the tool pass.
- 2026-12-28T13:59Z done
