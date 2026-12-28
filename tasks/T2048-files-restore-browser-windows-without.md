---
id: T2048
title: Files — Restore browser windows without confusing a disk with Home
status: done
owner: apps-disk-history
area: apps
created: 2026-12-27
updated: 2026-12-27T12:27Z
parent: T2031
---

## Goal

Check what happens to a saved window and its navigation history when an external volume goes away. A Home folder and a new disk can both have the same relative path.

Use generated folders and simulated mounts while the disk service is in development. Leave the choice of where to show an unavailable folder open.

## Done when

- [x] Trace how the current window state and navigation handle the same path in two roots. Include a delayed navigation result and a fresh process.
- [x] Try a way to keep old locations from reaching Home or a replacement. Check that an unrelated window retains its own state and record what needs the installed system.

## Log

- 2026-12-27T12:22Z started: Tracing saved visits and delayed navigation when two roots use the same folder names.
- 2026-12-27T12:23Z The saved row, Back and Forward entries, and a pending desktop Open each compare only a relative path. Startup subscribes to that path in the Home cache before opening the saved window.
  - I will try a separate opening key in the existing path encoding. Its lookup stays in memory. An unresolved key must stop before any listing, even if the selected names match.
- 2026-12-27T12:25Z The current hook saw no move between two Archive folders. With a simulated disk selector a cold Back result highlighted a matching file on a replacement. A new process read Home at the saved disk path. Matching generated identity bytes also restored the highlight.
  - In the trial, the late result and the new process made zero replacement or Home reads for the missing opening. Parent at the root stayed put. Checking whether a dead Back entry strands earlier Home history.
- 2026-12-27T12:25Z checked: Trace how the current window state and navigation handle the same path in two roots. Include a delayed navigation result and a fresh process.
- 2026-12-27T12:26Z A guard on the last history entry stranded the earlier Home visit. In a comparison Back and Forward skipped only a confirmed gone opening. Both reached the correct Home folders without a disk read. The other window retained selection, placement, view, size, sidebar and sort order.
  - Replay with python3 -B build/t2048/run.py. See the README and evidence in build/t2048. Startup and proof routing were simulated. Production still needs a migration, checks before subscriptions and proof capture, and installed Linux tests. No fallback chosen.
- 2026-12-27T12:26Z checked: Try a way to keep old locations from reaching Home or a replacement. Check that an unrelated window retains its own state and record what needs the installed system.
- 2026-12-27T12:27Z Reviewed the navigation changes and reran all four processes. Rejecting the next unavailable visit alone stranded the Home visit behind it. Skipping confirmed removals kept Back and Forward usable.
  - The startup check ran before the simulated folder subscription. Apply that order to the real launch path and saved selection checks during integration.
- 2026-12-27T12:27Z done

## Result

The generated Archive folders showed why a saved location needs both the volume opening and the relative path. The trial made no Home or replacement reads for a missing opening. Parent stayed at the volume root and the other window kept its selection, view and size.

The service and startup routing were simulated. T2031 still needs storage compatibility, installed checks and a design for unavailable folders.
