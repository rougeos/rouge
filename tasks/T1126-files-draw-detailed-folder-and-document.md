---
id: T1126
title: Files — Draw detailed folder and document icons at several sizes
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T00:50Z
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
- 2026-12-24T00:45Z unblocked: Kit shared the first six file kinds. Compare them in a separate copy of the T775 folder views before changing the registered design.
- 2026-12-24T00:45Z Preparing the first Kit drawings in a private copy of the signed Folder Views sample at 3b11f37cb. The registered preview stays unchanged.
- 2026-12-24T00:47Z The registered renderer predates T676. Kit T1141 tracks the missing List row tint and fill. A separate copy is checking the drawings with a newer renderer.
- 2026-12-24T00:48Z The T775 renderer predates Kit’s T676 support for faint ink and filled-only drawings. Columns uses List, which also lacks per-row icon colors. Found a compatible newer module and will compare the same Files sample in both.
- 2026-12-24T00:49Z Confirmed the older host draws no icons in Columns rows with the new glyphs. Compare the Columns PDF light and dark drawings in build/t1126/t775-1 and build/t1126/tone-1.
  - Replayed the signed T775 Files sample and the same six overlays on f33e18517. Its existing stamped renderer restores both the glyphs and the 30% fill. All Columns row glyphs inherit the same ink until Kit T1141.
- 2026-12-24T00:50Z Reviewed the two Columns drawings side by side. The old renderer dropped all the row icons and kept the detail icon. The newer one showed the row drawings. Folder tint and selected ink await T1141. The revised art is available.
