---
id: T1072
title: Files — Enter the selected folder before submitting a Save draft
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:00Z
parent: T659
---

## Goal

In the chooser trial, confirming a selected folder in Save could submit the draft in the current folder. Calling navigation immediately after selecting the row could also leave the person in place.

Route folder activation and confirmation through the committed selection. Keep editing the Save name separate from navigating into a selected folder. Work on controller behavior while T659 waits on design.

## Done when

- [ ] Enter a single selected folder from Open or Save with the default action or row activation. Recheck a linked folder. No folder activation can submit a name or grant a folder.
- [ ] Keep the draft on entry. Return focus to the name or edit it to clear a navigation selection. Require fresh evidence for Save and Replace. Ignore stale actions, changed targets and cancellations.
- [ ] Check the controllers together with the request adapter on generated files. Retain the real Table and installed desktop checks for T659. Verify on both Linux targets before landing.

## Log

- 2026-12-23T21:56Z started: Replaying ordinary folder activation and Save name handling with the signed T943 controller and T1069 adapter. Keeping the presentation and desktop route unchanged.
- 2026-12-23T21:57Z Replayed the signed T943 and T1069 sources together under Linux arm64 with generated files. The ordinary-folder default submitted the Save draft to its current folder. A link stayed selected after a name-only update.
  - Kit T947 and T1001 call selection before row activation in one turn. Return belongs to the default action. Both paths need the same guard on the committed selection.
- 2026-12-23T22:00Z Added five focused checks on folder entry, the name field, mixed and superseded selections, delayed visits, cancellation and Replace. All five failed on the previous controller and pass on the change. Files types, structure and 150 focused arm64 tests passed.
  - The controller defers folder navigation only. A presenter must check the original gesture time in the live dialog before dispatching an activation or confirmation. A later selection commit cannot authorize Save.
