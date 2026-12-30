---
id: T374
title: Fonts: the missing weights of Noto for non-Latin scripts
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-29T21:12Z
---

## Goal

Non-Latin scripts have the weights the design uses.

freedesktop-sdk's Noto element leaves out the semi, extra and condensed files, and its CJK element installs only the Regular and Bold collections. So on the image every non-Latin script draws the design's semibold (600) as Bold, and Han, Japanese and Korean draw medium (500) as Regular (shown by the desktop side's probe, T251).

Filling them in means an element of our own for the missing weights, since freedesktop-sdk's elements are not patched. It costs image size (to measure: the CJK collections are large) and every update carries it.

Not a brick: it makes text better, nothing waits on it. To place when the design's weights are settled and the image's size budget is known (D191's trial measures the latter).

## Done when

- [x] The size of each missing weight is measured, and the ones worth carrying are chosen with the desktop coordinator
- [ ] An element of ours installs them, and the probe shows 500 and 600 drawn as themselves

## Log

- 2026-12-22T01:58Z Coordinator: found by T373's agent: Noto is only in the TEST stack (oci/test/stack.bst). The product images carry 88 fonts and no Noto family, so the preferences file changes nothing there today. Which font families the product image carries is part of this task, before the weights
- 2026-12-29T19:12Z started
- 2026-12-29T19:21Z Measured, nothing changed: one variable CJK Sans file plus the sans SemiBold files gives weights 500 and 600 for about 0.5 MB more on disk and 7 MB less compressed.
- 2026-12-29T19:21Z Not yet seen drawn; which to carry is a question for the desktop's coordinator.
- 2026-12-29T20:03Z Looking at the variable CJK Sans drawn on a TEST image, before any change.
- 2026-12-29T20:46Z Seen drawn: our apps and GTK draw all four weights of the variable CJK Sans right.
  - Qt apps and Chromium do not (Qt: bold far too heavy; Chromium: falls back to the serif face).
  - No change: the static CJK files stay.
- 2026-12-29T20:47Z Coordinator: the variable file is dropped. Next piece: the SemiBold files of the other scripts. Medium for Chinese, Japanese and Korean (18.4 MB) is recommended against; asked of the desktop.
- 2026-12-29T20:48Z Started the SemiBold piece: first checking which Noto families the product image carries.
- 2026-12-29T20:48Z Noto and Noto CJK are now in every image, product ones included (since 27 December, T172): the element goes beside them in the system stack.
- 2026-12-29T20:50Z The desktop's coordinator agrees: no weight 500 for Chinese, Japanese and Korean.
- 2026-12-29T20:57Z The element builds: 52 SemiBold files, the measured list, 7.4 MB (3.4 MB compressed). Next: seen drawn on a TEST image.
- 2026-12-29T21:11Z Seen on a TEST image: 600 in Arabic, Devanagari, Hebrew, Thai and Cyrillic is now its own SemiBold, not Bold (Pango; our renderer for Arabic, Devanagari, Hebrew).
  - Pushed on base/semibold, not yet run by a workflow; for the coordinator to read.
- 2026-12-29T21:12Z checked: The size of each missing weight is measured, and the ones worth carrying are chosen with the desktop coordinator
- 2026-12-29T21:12Z Coordinator: read, and the pictures looked at. Arabic, Devanagari and Hebrew now draw weight 600 as itself, in our renderer and in Pango. Accepted for image 31.
  - 52 files, 7.4 MB on disk, 3.4 MB compressed, in every image. Medium for Chinese, Japanese and Korean is left out on purpose, so 500 stays Regular there and 600 stays Bold.
