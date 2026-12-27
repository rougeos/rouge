---
id: T2048
title: Files — Restore browser windows without confusing a disk with Home
status: in-progress
owner: apps-disk-history
area: apps
created: 2026-12-27
updated: 2026-12-27T12:22Z
parent: T2031
---

## Goal

Check what happens to a saved window and its navigation history when an external volume goes away. A Home folder and a new disk can both have the same relative path.

Use generated folders and simulated mounts while the disk service is in development. Leave the choice of where to show an unavailable folder open.

## Done when

- [ ] Trace how the current window state and navigation handle the same path in two roots. Include a delayed navigation result and a fresh process.
- [ ] Try a way to keep old locations from reaching Home or a replacement. Check that an unrelated window retains its own state and record what needs the installed system.

## Log

- 2026-12-27T12:22Z started: Tracing saved visits and delayed navigation when two roots use the same folder names.
