---
id: T1072
title: Files — Enter the selected folder before submitting a Save draft
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:56Z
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
