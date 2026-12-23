---
id: T994
title: Files — Prepare the recovery preview with the shared table and filename controls
status: done
owner: t994-files-design
area: apps
created: 2026-12-23
updated: 2026-12-23T19:36Z
parent: T866
---

## Goal

T861 and T871 have reached main. Prepare a combined design in scratch with the original T866 work. Show the same recovery actions under the headers and keep similar filenames distinguishable. Follow the existing text guidance from T862.

Keep the current owner preview unchanged until review. Leave behavior checks and workflow verification for the approved design.

## Done when

- [x] Identify the exact Kit version and renderer. Compare the selected and unselected filenames, empty table and failed read at 680 × 360 in both themes offscreen where possible. Explain any missing input.
- [x] Hand off a focused design patch for coordinator review. State what the registered preview would need and what depends on the owner.

## Log

- 2026-12-23T19:28Z started: Checking Kit and renderer identity for the combined Files design. The registered T866 worktree and owner thread remain unchanged.
- 2026-12-23T19:30Z Main d4b69b9f6 needs native input e963469ea0934e37dd163cab, renderer f17fb003c. No saved Mac module matches. The isolated T866 and shared-control patch passes the scoped Files typecheck on this main.
  - The earlier 171946f81 Kit tree contains both public controls and has a matching prebuilt module. Apps requested a clearly labeled comparison drawn with that exact pair. The owner display is off. Only offscreen drawing will run.
- 2026-12-23T19:31Z Drew the eight T866 samples before and after the two FilesTable changes on Kit 171946f81 with its own matching module fe8e0a215f8d17cd27f935ca. Also drew an unselected copy of Similar Names. All 34 drawings completed offscreen.
  - At 680 × 360 the three rows retain rev 01.pdf, rev 02.docx and rev 02.pdf in light and dark. Name and Kind remain above the failed read and empty folder actions. The toolbar subtitle and Favorites label still look faint. No Kit colors were overridden.
- 2026-12-23T19:32Z Handoff in build/t994/review.html, design.patch and README.md. Only FilesTable changes from T866. The table record reuse and native lookup changed after 171946f81, and the renderer pin advanced. The single-line truncation and table recovery props are unchanged.
  - The registered preview would need current Kit and canvas together, the matching native module, and Similar Names in its focused entries. The owner’s review and later behavior checks remain separate.
- 2026-12-23T19:32Z checked: Identify the exact Kit version and renderer. Compare the selected and unselected filenames, empty table and failed read at 680 × 360 in both themes offscreen where possible. Explain any missing input.
- 2026-12-23T19:32Z checked: Hand off a focused design patch for coordinator review. State what the registered preview would need and what depends on the owner.
- 2026-12-23T19:33Z Reviewed the two changes in FilesTable and the comparison drawn with the matching earlier Kit build. Both filename endings and revisions are distinct. The failed read and empty folder retain their headers. The item count and Favorites still need T862. Keep the registered preview intact until the newer Kit and canvas can run together.
- 2026-12-23T19:36Z done

## Result

The reviewed design comparison is in c6471b11f. The selected filename keeps its extension and revision. A failed folder keeps the column headers above the recovery actions.

The comparison used a matching earlier renderer. The actual preview and owner review remain in T866.
