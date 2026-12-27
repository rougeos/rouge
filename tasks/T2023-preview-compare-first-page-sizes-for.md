---
id: T2023
title: Preview — Compare first-page sizes for portrait and landscape PDFs
status: in-progress
owner: Preview document agent
area: apps
created: 2026-12-27
updated: 2026-12-27T10:09Z
parent: T103
---

## Goal

D542 calls for a new PDF window to fit its first page inside a square limit. Compare possible side lengths on paper and trace what the current reader and window host know before a window appears.

Use generated page dimensions and the existing Preview layout. Leave the final size and the visual comparison with the owner. Keep the running T643 design, the app package and the installed system unchanged.

## Done when

- [ ] Trace the first available page dimensions and handoff to Kit. Identify what a PDF can tell the window while loading, after it appears and when turning a page.
- [ ] Compare at least two limits with portrait and landscape pages. Include the existing gutters, toolbar, minimum window and a small work area. Distinguish display points from decode pixels.
- [ ] Independently check the numbers and the delivery constraints. Prepare the concrete choices for a design comparison without picking a limit.

## Log

- 2026-12-27T10:09Z started
