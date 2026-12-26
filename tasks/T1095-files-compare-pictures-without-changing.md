---
id: T1095
title: Files — Compare pictures without changing an attachment selection
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:07Z
parent: T659
---

## Goal

Follow Quick Look through an Attach request with several selected files. A person may want to compare pictures before sending them. Establish what Files can show without changing which files will be attached.

Use the existing single-picture reader and a generated folder. Keep the design in T650 and T659 and leave any choice of interaction open.

## Done when

- [x] Record what the current chooser does with one and several selections, a filter change and a late picture. Check the names and order actually returned to the caller.
- [x] Compare a temporary preview of one selected item with ordinary row selection. Keep the original selection, unrelated dialogs and Save draft intact. Never grant access during browsing. Report whether the current controller can do this and exactly what remains.

## Log

- 2026-12-23T23:00Z started
- 2026-12-23T23:01Z Following the public chooser and Quick Look controllers on signed T1092. Comparing ordinary row selection with one temporary preview, including a late result, filter changes and an independent Save request.
- 2026-12-23T23:04Z On signed T1092, choosing Second then First drops the late First picture and confirms both in that order. Selecting First to preview it confirms only First. A deliberate filter narrowing to Second confirms Second with the matching original identity.
  - Giving a one-name state to the whole chooser showed a picture but disabled selection and confirmation. Trying a temporary target confined to the picture reader.
- 2026-12-23T23:04Z checked: Record what the current chooser does with one and several selections, a filter change and a late picture. Check the names and order actually returned to the caller.
- 2026-12-23T23:06Z Nine cases passed on signed T1092 and with T1088 in the temporary copy. Using only a single-name view for the existing Quick Look reader kept both selected names and matching identities in original order after changing sort. No extra selection read. An independent Save kept its hidden draft and still required Replace.
  - The folder cache can reuse a row across a refresh. The trial ties focus to the request snapshot as well as the exact selected visible name. It rejects an older snapshot even when the same row survives.
- 2026-12-23T23:07Z Final replay adds a delayed target kept through sort and a filter. Ten of ten passed both alone and with T1088, plus Files types. One foreground read per picture and no restart for sort. All 17 tracked files closed. All 16 pixel results released, including one published thumbnail retired by the probe.
  - The caller received the controlled choice and filter. Exact bytes and identities were checked at pinChoice. No desktop or grants. Reproduction and constraints in build/t1095/README.md.
- 2026-12-23T23:07Z checked: Compare a temporary preview of one selected item with ordinary row selection. Keep the original selection, unrelated dialogs and Save draft intact. Never grant access during browsing. Report whether the current controller can do this and exactly what remains.
- 2026-12-23T23:07Z blocked: Waiting for Apps review of the comparison. T1098 covers the controller. Presentation remains open in T650 and T659.
- 2026-12-23T23:07Z done

## Result

In Attach, selecting a picture for Quick Look can drop the other files. Passing one name to the picture reader alone preserved the full selection, its order and the separate Save draft. Changing a filter deliberately still narrows the selection.

Repeated ten checks on 45c7e3251 and with T1088. Each replay closed 17 files and released 16 decoded images. No app received access. T1098 covers the controller. T659 retains the real presentation and key behavior.
