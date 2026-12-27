---
id: T1376
title: Files — Keep a destination choice tied to its original selection while browsing
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:06Z
parent: T1343
---

## Goal

Check the existing Copy To and Move To controllers while choosing a folder. Does a resize, a change to a different row or a file arriving in a busy source folder silently dismiss the chooser? Compare those events with actual selection changes and a replacement under the selected name.

Identify which notifications reach a real mounted browser and what can be kept without giving up the checks on sources, parent folders and the destination.

## Done when

- [x] Run the browser controller, chooser and queue on generated folders with a pending choice. Compare the harmless and material changes before confirmation and while preparing. Record any visible interruption, admissions and filesystem changes.
- [x] Provide a repeatable example, proposed scope if warranted and the behavior that must stay unchanged. Keep design and production code unchanged.

## Log

- 2026-12-24T09:53Z started
- 2026-12-24T09:55Z The transfer hook ties the visit to the entire window state, folder snapshot and ordered rows. The SQLite navigation reader selects only path, selection and sort direction. I will measure its notifications separately from cache updates, before confirmation and during preparation. The shipped Files screen has no command binding for this hook.
- 2026-12-24T09:57Z The first mounted trial reached the actual resize callback and selection-proof write. Both preserved the chooser, as did sidebar changes and a different browser row. A new file or a change to another JPEG produced a fresh listing and canceled either command with no remaining status. The same selected row object survived even a replacement at that name, so row reuse cannot prove identity.
- 2026-12-24T10:01Z A real macOS source watch, a controlled rename and an explicit prepareForOpen all retired the old snapshot and its stamp on same-name replacement. The row object was reused. With notification held back the old snapshot and stamp remained together. The simulated Linux path could privately stage the replacement identity, but the final stamp check refused all six delayed cases before group admission.
- 2026-12-24T10:01Z checked: Run the browser controller, chooser and queue on generated folders with a pending choice. Compare the harmless and material changes before confirmation and while preparing. Record any visible interruption, admissions and filesystem changes.
- 2026-12-24T10:03Z Two locked runs agreed on 156 cases each at 63d4df3ed, including 14 real macOS source watch cases. Unrelated arrivals and picture changes retired the request both at the chooser and in preparation. Four already admitted operations finished once. No replacement was admitted in 40 trials.
  - The first safe scope is to distinguish a listing change from an explicit cancellation. To continue after a refresh, preserve and compare the original parent, exact names in order and every item identity. Keep the existing destination and final stamp checks.
  - Generated files, mounted nonvisual hooks and controlled Kit replies only. The queue trials used the Linux logic with macOS directory handles. No production edits, UI or native Linux verification.
- 2026-12-24T10:03Z checked: Provide a repeatable example, proposed scope if warranted and the behavior that must stay unchanged. Keep design and production code unchanged.
- 2026-12-24T10:03Z blocked: Awaiting Apps review of the replay and proposed scope.
- 2026-12-24T10:05Z unblocked
- 2026-12-24T10:06Z Verified both recordings against the assertions and compared with a fresh 156-case replay. An initial attempt timed out after 55 seconds. The second matched both originals, including 14 real watch cases and 40 replacements with zero admissions.
  - The listing change can silently interrupt a pending choice. Treat it as stale in the same window under T1381. Retrying is explicit. A name or a reused row cannot identify the original item.
- 2026-12-24T10:06Z done

## Result

Resize and sidebar changes preserved the choice. A new sibling or unrelated JPEG edit ended it, even with the same selection. The existing final checks prevented acting on replacements.

The watch ran on macOS. Transfer admission used controlled replies. T1381 follows up on the interruption and T797 retains the window design.
