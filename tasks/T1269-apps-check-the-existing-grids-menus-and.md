---
id: T1269
title: Apps — Check the existing grids, menus and pane edges against Kit
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:06Z
parent: T854
---

## Goal

Review the Apps screens and current design work after Kit T1213, T468 and T154. Include Files icon and column views, the Store and the existing actions that remove or replace a document. Distinguish a pane’s leading or trailing edge from a physical side.

Use a source review with the current design registrations. Leave the previews and all visual checks for their design rounds. No changes to components or owner decisions.

## Done when

- [x] List which sources and design revisions were read and any gaps. Identify custom grids with missing cells, confirmed destructive menu actions without their intended emphasis and physical directions that should follow the reading direction.
- [x] Distinguish the live screen from design examples and helper code. Record any actual issues on the relevant work and state what still needs a running check once the owner approves the design.

## Log

- 2026-12-24T06:00Z started
- 2026-12-24T06:03Z Read all 18 active preview registrations and compared their local sources with main e9cffbf64 and kc-h 3cc4395d2. Both Files column examples use border-r for the trailing pane separator. Checking the Kit versions and the actual controls before recommending changes.
- 2026-12-24T06:04Z The current Files table and both design IconGrid components supply grid cells. Store tiles are labeled pressables in a layout. Found no destructive command-menu declaration missing emphasis. Replace File, app removal, reset, data deletion and Force Quit use confirmation dialogs.
  - T775 and T1133 should use border-e in filesColumns.tsx:55 after adopting T154. Both registered compilers and main still reject that spelling. Kit maps it to the same width as border-r on kc-h. No pixel defect inferred.
  - Recorded all 18 registrations, source hashes, per-task findings and deferred runtime checks in build/t1269/README.md. No preview or source changes.
- 2026-12-24T06:04Z checked: List which sources and design revisions were read and any gaps. Identify custom grids with missing cells, confirmed destructive menu actions without their intended emphasis and physical directions that should follow the reading direction.
- 2026-12-24T06:06Z Replayed the scan against all 18 registrations plus main and the next Kit tree. All 1,392 source entries matched. T775 and T1133 now carry the trailing separator change for their next Kit update.
  - Found no missing grid cells or destructive menu flags in the reviewed sources. Accessible names and counts, dialog defaults and reading order still need runtime checks after approval.
- 2026-12-24T06:06Z checked: Distinguish the live screen from design examples and helper code. Record any actual issues on the relevant work and state what still needs a running check once the owner approves the design.
- 2026-12-24T06:06Z done

## Result

Reviewed all 18 active previews, main and the next Kit tree. Both Files column examples should adopt the logical trailing border after Kit T154. Recorded the follow-up in T775 and T1133.

Source review only. No design edit, runtime or screen reader check.
