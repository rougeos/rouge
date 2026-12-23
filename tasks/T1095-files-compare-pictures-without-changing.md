---
id: T1095
title: Files — Compare pictures without changing an attachment selection
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:04Z
parent: T659
---

## Goal

Follow Quick Look through an Attach request with several selected files. A person may want to compare pictures before sending them. Establish what Files can show without changing which files will be attached.

Use the existing single-picture reader and a generated folder. Keep the design in T650 and T659 and leave any choice of interaction open.

## Done when

- [x] Record what the current chooser does with one and several selections, a filter change and a late picture. Check the names and order actually returned to the caller.
- [ ] Compare a temporary preview of one selected item with ordinary row selection. Keep the original selection, unrelated dialogs and Save draft intact. Never grant access during browsing. Report whether the current controller can do this and exactly what remains.

## Log

- 2026-12-23T23:00Z started
- 2026-12-23T23:01Z Following the public chooser and Quick Look controllers on signed T1092. Comparing ordinary row selection with one temporary preview, including a late result, filter changes and an independent Save request.
- 2026-12-23T23:04Z On signed T1092, choosing Second then First drops the late First picture and confirms both in that order. Selecting First to preview it confirms only First. A deliberate filter narrowing to Second confirms Second with the matching original identity.
  - Giving a one-name state to the whole chooser showed a picture but disabled selection and confirmation. Trying a temporary target confined to the picture reader.
- 2026-12-23T23:04Z checked: Record what the current chooser does with one and several selections, a filter change and a late picture. Check the names and order actually returned to the caller.
