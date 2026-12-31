---
id: D542
title: Open another document in a new Preview window
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/17-first-party-apps.md
---

# Open another document in a new Preview window

Open a different document in its own window. Size a new PDF window around its first page, preserving the page’s proportions inside a square limit.

**Status** — Decided on 26 December 2026 by the owner in T685.

## Context

PDF pages have physical dimensions. A letter page has no single natural pixel size to use for a new window.

## Options considered

Reuse the current window or open a new one. Fit every PDF into a fixed 920 × 620 window or size the window around the page.

## Why

The owner preferred a separate window and the page-based sizing of Apple Preview. A square limit gives portrait and landscape pages the same maximum long edge.

## Consequences

The owner approved the portrait and landscape examples in T643 on 30 December 2026. The trial used a 728-point square, which gives the sample portrait page the same 520-point width as Peek. The page fills the content area without an extra margin. Allow for the available work area and window controls. A restored window keeps its saved size where possible.

## Relationship to earlier decisions

[D522](D522-preview-image-scale.md) still sets the scale for images. [D501](D501-restoring-work-in-apps.md) still covers restored windows.

## Specifications

See [Image size in Preview](../specs/17-first-party-apps.md#image-size-in-preview).
