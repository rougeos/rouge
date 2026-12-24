---
id: T1166
title: Files — Try discovering a folder copy without blocking Quick Look
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:51Z
parent: T797
---

## Goal

Before Files can copy a folder, it needs to count and identify its contents without keeping every directory open. A long walk should leave the foreground free to read another file or cancel the transfer.

Use a generated tree only, no destination writes and no real Home. Keep the study independent of the Kit operations for creating folders (T1164) and the final naming question (T1163).

## Done when

- [ ] Measure time to first entries, total time and peak open directory count. Include nested and empty folders, dot names, different exact byte names and an unsupported link. Never follow links. Report unsupported or incomplete inputs separately.
- [ ] Request a Quick Look read during the walk, then cancel a second walk. Confirm open handles close, the selected picture stays current and no late discovery changes the canceled result. Report limits, including anything that still depends on Kit.

## Log

- 2026-12-24T01:51Z started
- 2026-12-24T01:51Z Measuring a bounded source discovery only, using exact names and per-folder identity checks. I will compare a foreground JPEG read while idle and during the walk, plus cancellation while an identity batch is outstanding. All three Linux guest slots are currently occupied.
