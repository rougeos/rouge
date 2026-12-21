---
id: T192
title: Canvas: an entry file added while it runs drops out of the list at the next hot update
status: done
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T13:41Z
---

## Goal

Found by the coordinator on 2026-12-18 in the owner's running canvas:
- three entry files added to the folder after the canvas had started (landed one after another during the morning) were listed after their own hot update, then all three dropped out of the list at the next hot update of an unrelated file;
- health still answered ok with no failed file (156 entries from 34 files, where a fresh listing of the folder finds 37 files).

A restart brought them back.

So an entry file created while the canvas runs is not kept across later updates, and health does not notice that the list is short.

## Done when

- [ ] The cause found; an entry file created while the canvas runs stays listed across every later hot update; a check: add a file, change another twice, the new file's entries are still listed
- [ ] The health request compares the listed files with the entry files in the folders and reports a file that is on disk and not listed

## Log

- 2026-12-18T12:12Z assigned: canvas agent
- 2026-12-18T12:12Z started
- 2026-12-18T12:23Z Reproduced on the remote machine (headless canvas on apps/canvas and a scratch folder):
  - an added entry file is listed after its own update and after two updates of another entry file, then drops out when the canvas's own component is updated (Agent.tsx touched), and health stays ok with the file count unchanged.
  - Cause: a hot update of the canvas's components remounts it, and the remount loads the entry list main.tsx imported at launch, not the one read since;
  - the control bridge also reported that launch list as `files`.
  - Fix: the entries module keeps its latest list where the remount finds it, the loaded state carries the list it was read from (reported as files), and health compares that list with the entry files on disk (`unlisted`, ok false while there is one).
  - With the fix the same steps keep the file listed.
- 2026-12-18T12:44Z Check added to the canvas control suite (tests/conformance/canvas-control.mjs, added-file): an entry file added, another changed twice, the canvas's own component changed;
  - the file stays listed and health ok. Remote machine: fails on main (the canvas step drops it, health ok), passes twice with the fix;
  - with the fix's health and the old remount (proof of the health half), the canvas step reports health ok false with the file under unlisted.
  - Unit tests of packages/canvas and apps/canvas 23 of 23, typecheck clean. Pushed kit/t192 (82c36df4), run 50297747714.
- 2026-12-18T13:01Z Run 50297747714 (kit/t192 at 82c36df4, arm64) passed, all 7 jobs; in the conformance job canvas-control.added-file.stays-listed, added-file.removed and raw-example passed.
  - Ready for the coordinator to read and land.
- 2026-12-18T13:01Z Landed on main as ce514035 (run 50297747714 read: arm64 green, the two new checks included; merged tree type-checked).
  - The owner's canvas restarted on it: healthy, 162 entries from 37 files, nothing unlisted.
- 2026-12-18T13:41Z done

## Result

Landed as ce514035. Main's run 50300663009 on that commit read by the coordinator: passed, both architectures and the macOS compile, the new canvas control checks included.

The owner's canvas has run on it since, healthy, through three landings without a restart for an entry or an example.
