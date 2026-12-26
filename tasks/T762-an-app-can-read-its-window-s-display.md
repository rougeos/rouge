---
id: T762
title: An app can read its window's display scale
status: done
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
---

## Goal

An app cannot read its window's display scale today. Every app that shows pictures needs it: a thumbnail asked at scale 1 is soft on a sharp screen, and one always asked at 2 costs four times the memory.

A hook, useDisplayScale, gives the scale of the window a component is in and changes when the window moves to another display. Quick Look, Files' thumbnails and Preview use it with readPicture (T681).

## Done when

- [x] useDisplayScale gives the window's scale, 1.5 included, and renders again when it changes
- [ ] The same in Rust, and on macOS
- [x] A check on a window that changes scale; the docs and changes.md; a run read; landed

## Log

- 2026-12-23T11:24Z The interface is with the coordinator, before any code: useDisplayScale() gives a number, the scale of the window the component is in, and only its callers render again when it changes.
  - Two points to settle: what it gives before the window has its display, and what the same in Rust means while the Rust interface has no runtime.
  - It starts after T668.
- 2026-12-23T11:25Z Settled with the coordinator: always a number, never undefined. Before the window has its display, the last known scale, else 1, then a new render with the real one; the hook's comment says so.
  - In Rust: the event in kit-core and the reserved name, no hook, as the Rust interface has no runtime yet.
  - It starts after T668.
- 2026-12-23T11:32Z started
- 2026-12-23T11:39Z Written, on its own branch: the hook, the event the backend sends when the scale changes, the docs and the entry for the apps.
  - The renderer needs no patch: the scale is read where the window's view runs, which a change of scale alone runs again.
  - Its checks: four unit cases (passing), a behaviour part for a window and a shell surface as their display's scale changes, and one on macOS that switches the workflow machine's display.
  - A first build and run of the part on the remote machine is under way.
- 2026-12-23T11:56Z The first remote run (20261223-113932-d9cc): it builds, and on our compositor and in the session's a window reads 1, 1.5, 2 and 4/3 exactly, one render for each change, its size in points unchanged on ours. The parts beside it (shell, pictures, painter, shape, launches, closing, hold) are green.
  - Two lines failed. One was the check's own mistake: its last step set nothing.
  - The other is real and not of this change: a shell surface that comes up at 1.5 is drawn at 2 until its display gives the fraction, so the component reads 2 first. The hook's comment and the check say so.
  - A second run, with both corrected, is in the line.
- 2026-12-23T13:08Z Main and the closed-window fix are merged in: `kit/t762-display-scale` at 3e69bd997. Only docs conflicted.
  - Not compiled since the merges, and the corrected check has not run: the build machine takes no new run, its disk is short (12 GB free, 15 needed).
  - A hosted run is asked of the coordinator instead.
- 2026-12-23T14:51Z Main is merged in and the head is 3e69bd997. The coordinator lands it with the joint run 1223y, whose x86_64 half is going.
  - Nothing is left to do here until that run is read. T808 goes on meanwhile.
- 2026-12-23T15:06Z checked: useDisplayScale gives the window's scale, 1.5 included, and renders again when it changes
- 2026-12-23T15:06Z checked: A check on a window that changes scale; the docs and changes.md; a run read; landed
- 2026-12-23T15:06Z done

## Result

On main as 2dcfd00b6. Run 51351437019 read by the coordinator: green on arm64, x86_64 and macOS but for one test of T625's, which is not in what landed. In Rust only the name is reserved (kit/crates/kit has no code yet), so that item stays unticked and comes with the Rust interface. Per surface, for several displays, it is part of T808.
