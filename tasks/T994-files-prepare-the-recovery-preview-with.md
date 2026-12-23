---
id: T994
title: Files — Prepare the recovery preview with the shared table and filename controls
status: in-progress
owner: t994-files-design
area: apps
created: 2026-12-23
updated: 2026-12-23T19:31Z
parent: T866
---

## Goal

T861 and T871 have reached main. Prepare a combined design in scratch with the original T866 work. Show the same recovery actions under the headers and keep similar filenames distinguishable. Follow the existing text guidance from T862.

Keep the current owner preview unchanged until review. Leave behavior checks and workflow verification for the approved design.

## Done when

- [ ] Identify the exact Kit version and renderer. Compare the selected and unselected filenames, empty table and failed read at 680 × 360 in both themes offscreen where possible. Explain any missing input.
- [ ] Hand off a focused design patch for coordinator review. State what the registered preview would need and what depends on the owner.

## Log

- 2026-12-23T19:28Z started: Checking Kit and renderer identity for the combined Files design. The registered T866 worktree and owner thread remain unchanged.
- 2026-12-23T19:30Z Main d4b69b9f6 needs native input e963469ea0934e37dd163cab, renderer f17fb003c. No saved Mac module matches. The isolated T866 and shared-control patch passes the scoped Files typecheck on this main.
  - The earlier 171946f81 Kit tree contains both public controls and has a matching prebuilt module. Apps requested a clearly labeled comparison drawn with that exact pair. The owner display is off. Only offscreen drawing will run.
- 2026-12-23T19:31Z Drew the eight T866 samples before and after the two FilesTable changes on Kit 171946f81 with its own matching module fe8e0a215f8d17cd27f935ca. Also drew an unselected copy of Similar Names. All 34 drawings completed offscreen.
  - At 680 × 360 the three rows retain rev 01.pdf, rev 02.docx and rev 02.pdf in light and dark. Name and Kind remain above the failed read and empty folder actions. The toolbar subtitle and Favorites label still look faint. No Kit colors were overridden.
