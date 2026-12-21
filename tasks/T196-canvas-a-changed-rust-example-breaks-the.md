---
id: T196
title: Canvas: a changed Rust example breaks the hot update until a restart
status: done
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T13:41Z
---

## Goal

A change to a Rust code example makes the running canvas report a build failure.

Seen 2026-12-18 when stage 5 of T161 changed kit/crates/kit-macros/examples/cards.rs under the owner's running canvas:

health went to ok:

false with 'a saved file does not compile:

crates/kit-macros/examples/cards.rs:27:19:

Failed to parse source for import analysis because the content contains invalid JS syntax', and stayed so until the canvas was restarted (the file is read as text by the code examples' catalog; at start it loads fine).

The hot update of a file read as text must not go through the script parser.

## Done when

- [ ] Saving a change to a .rs example under a running canvas updates the Styling example's Rust code and leaves health ok
- [ ] A check holds it

## Log

- 2026-12-18T12:12Z started
- 2026-12-18T12:23Z Reproduced on the remote machine: a change to crates/kit-macros/examples/cards.rs makes health report a build error that stays.
  - Two causes: (1) the control API's check of a saved file compiles every node the graph holds for it, and a ?raw import also leaves a bare node of the file (there for updates only), which compiled as a script fails;
  - (2) dev mode does not watch crates/, so the page never updated on its own (only through the control API's own catch-up).
  - Fix: only nodes loaded with a query, or of files Vite compiles as modules, are compiled again; dev mode watches folders a host names under crates/, and the canvas names the Rust examples' folder.
- 2026-12-18T12:44Z Check added to the canvas control suite (raw-example): cards.rs saved under the running canvas (three lines in its shown part);
  - health stays ok, the Rust listing on the Styling page grows by three lines (1773 to 1833 points), the watcher saw the save itself (nothing missed), health ok after it is put back.
  - Remote machine: on main health reports the build error and every later request fails with it; with the fix it passes twice. Pushed kit/t192 (82c36df4), run 50297747714.
- 2026-12-18T13:01Z Run 50297747714 (kit/t192 at 82c36df4, arm64) passed, all 7 jobs; in the conformance job canvas-control.added-file.stays-listed, added-file.removed and raw-example passed.
  - Ready for the coordinator to read and land.
- 2026-12-18T13:01Z Landed on main as ce514035 (run 50297747714 read: arm64 green, the two new checks included; merged tree type-checked).
  - The owner's canvas restarted on it: healthy, 162 entries from 37 files, nothing unlisted.
- 2026-12-18T13:41Z done

## Result

Landed as ce514035. Main's run 50300663009 on that commit read by the coordinator: passed, both architectures and the macOS compile, the new canvas control checks included.

The owner's canvas has run on it since, healthy, through three landings without a restart for an entry or an example.
