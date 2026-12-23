---
id: T759
title: Files — Reopen the existing window database with per-app directories
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:22Z
parent: T682
---

## Goal

Check how the Files database and thumbnail cache will use the directories supplied by OS T756 and Kit T757. A change of launch environment must not leave a person with an empty window database.

First try existing and fresh accounts under generated homes. Use an isolated copy of Files and the actual SQLite database. Keep this trial separate from a change to the installed app. Do not invent a fallback to a shared cache.

## Done when

- [ ] Reopen two saved windows under the proposed layout and check their folder, sort and exact selections. Switching launch environments must never copy or replace the database.
- [ ] Try absent cache and temporary locations, the old session-wide cache and a restored placeholder. Check that window restoration still works and shared directories are untouched.
- [ ] Report the minimum Kit interface and any gap in OS provisioning. Separate evidence from generated inputs from checks that require the image. Coordinate any production changes with T756 and T757.

## Log

- 2026-12-23T11:21Z OS is covering installed handlers and fonts after the directory change. This task checks the existing Files database. Use the supported Kit interface when available, keeping generated trial locations separate from production.
- 2026-12-23T11:22Z OS and Kit are checking how a launched program gets its own environment. Private data and cache paths must not carry over from Files to an unrelated app. The OS change waits for T625. The generated database trial can proceed independently.
