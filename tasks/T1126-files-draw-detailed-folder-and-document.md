---
id: T1126
title: Files — Draw detailed folder and document icons at several sizes
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T00:12Z
blocked: Awaiting the first reviewed drawings from Kit T1128 for the Files views.
parent: T775
---

## Goal

Owner, 2026-12-24 UTC, in T775

Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style.

Draw original scalable artwork for the file types that Folder Views actually shows. Match the stroke, curves and legibility of the controls at small sizes. Give the large tiles enough detail for quick recognition. Review both appearances in T775.

## Done when

- [ ] Compare distinct small and large drawings of folders and common file types at their actual sizes. Preserve clear silhouettes, legible details and contrast when selected.
- [ ] Show the drawings in Files alongside List, Columns and Large Icons for the owner to review in T775. Keep source artwork editable and independent of thumbnail generation.
- [ ] After approval check the chosen icons, confirm the right file types use them and land with Kit on both architectures.

## Log

- 2026-12-24T00:11Z started
- 2026-12-24T00:12Z assigned: apps-coordinator
- 2026-12-24T00:12Z Measured the icon slots in the T775 branch. Both row views use 16 pt. The detail pane uses 64 pt and Large Icons uses 96 pt.
  - Kit T1128 will supply the original Astra drawings. Review PDF and text side by side at 16 pt, folder tint and selected ink, then the detail pane and grid alongside thumbnails in both appearances.
- 2026-12-24T00:12Z blocked: Awaiting the first reviewed drawings from Kit T1128 for the Files views.
