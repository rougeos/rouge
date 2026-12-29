---
id: T374
title: Fonts: the missing weights of Noto for non-Latin scripts
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-29T20:03Z
---

## Goal

Non-Latin scripts have the weights the design uses.

freedesktop-sdk's Noto element leaves out the semi, extra and condensed files, and its CJK element installs only the Regular and Bold collections. So on the image every non-Latin script draws the design's semibold (600) as Bold, and Han, Japanese and Korean draw medium (500) as Regular (shown by the desktop side's probe, T251).

Filling them in means an element of our own for the missing weights, since freedesktop-sdk's elements are not patched. It costs image size (to measure: the CJK collections are large) and every update carries it.

Not a brick: it makes text better, nothing waits on it. To place when the design's weights are settled and the image's size budget is known (D191's trial measures the latter).

## Done when

- [ ] The size of each missing weight is measured, and the ones worth carrying are chosen with the desktop coordinator
- [ ] An element of ours installs them, and the probe shows 500 and 600 drawn as themselves

## Log

- 2026-12-22T01:58Z Coordinator: found by T373's agent: Noto is only in the TEST stack (oci/test/stack.bst). The product images carry 88 fonts and no Noto family, so the preferences file changes nothing there today. Which font families the product image carries is part of this task, before the weights
- 2026-12-29T19:12Z started
- 2026-12-29T19:21Z Measured, nothing changed: one variable CJK Sans file plus the sans SemiBold files gives weights 500 and 600 for about 0.5 MB more on disk and 7 MB less compressed.
- 2026-12-29T19:21Z Not yet seen drawn; which to carry is a question for the desktop's coordinator.
- 2026-12-29T20:03Z Looking at the variable CJK Sans drawn on a TEST image, before any change.
