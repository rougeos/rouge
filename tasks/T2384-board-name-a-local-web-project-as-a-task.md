---
id: T2384
title: Board: name a local web project as a task's preview with one command
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T13:03Z
parent: T2375
---

## Goal

Open Page can show a project that runs on this machine: the preview window starts its server and ends it again (T2375).

Today whoever sets that up writes the project's folder by hand into the untracked file `build/preview/targets.json`. The Flatpak work asked for an option of `tools/task preview` that writes it: `--dev-server FOLDER`, and `--route` for the page to open.

It holds nobody up.

## Done when

- [ ] One command sets a local project and its route as a task's preview, and the project's path stays out of the task file
- [ ] The tool's tests cover it, and `kit/docs/design-rounds.md` says it
