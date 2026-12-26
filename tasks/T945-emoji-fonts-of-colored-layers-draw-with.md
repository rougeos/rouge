---
id: T945
title: Emoji: fonts of colored layers draw with dark edges
status: done
owner: t131-emoji
area: kit
created: 2026-12-23
updated: 2026-12-23T20:09Z
---

## Goal

An emoji font made of colored vector layers draws with edges that are too dark in our apps.

The renderer hands the layers' pixels on already multiplied by their opacity, to code that takes them as plain. Fonts made of pictures, the kind chosen for our emoji, do not use that code. It shows with a font a person installs, and in the comparison preview's Color vector set.

## Done when

- [x] A made font of two layers with soft edges is drawn right over white and over black, and the check fails without the change
- [x] The renderer's pin holds the change

## Log

- 2026-12-23T17:43Z started
- 2026-12-23T17:46Z The change is written, with a check; a hosted job tries it without and with the patch.
  - Cause: the renderer paints the colored layers in premultiplied color, and keeps them where straight color is expected. A pixel half covered is so multiplied by its opacity twice.
  - The patch makes the pixels straight before they are kept: a few lines in one file. The two other users of these pixels read the opacity alone, which does not change.
  - The check makes a font of two layers as it runs, a translucent diamond with an opaque one on it, all edges soft, and draws one emoji on white and on black. The two pictures give each pixel's coverage, and so the color it must have. No maker's font is used.
  - Branch kit/t945-emoji-layers, made on kit/joint-k2, whose pin is the renderer's head the patch is made against.
- 2026-12-23T17:54Z The hosted trial (gh-51398234970, arm64 Linux) passed: the check fails without the patch and passes with it.
  - Without: the font is drawn, and the worst pixel is 54.8 of 255 from the color it must have. 4 is allowed.
  - With: the worst is 1.1. The parts new-emoji, inline-text and fallback-fonts pass too.
  - The pictures were looked at: without the patch the translucent yellow layer is a muddy gray-brown, with it a clean yellow, on white and on black.
  - Not covered: x86_64 and macOS. Fonts with version 1 layers (gradients) end in the same few lines, but the made font has version 0 layers.
  - Branch kit/t945-emoji-layers is at 81479c253. Its part emoji-layers fails until the renderer's pin has the patch, so the two land together.
- 2026-12-23T17:54Z checked: A made font of two layers with soft edges is drawn right over white and over black, and the check fails without the change
- 2026-12-23T19:34Z The patch is in the renderer's next version (ebdc7cf0, commit f847c17c), and I compared that commit with the patch as tried: the same.
  - The base of the next joint tree (kit/base-d) has that version as its pin and the check emoji-layers.
  - No work is left on my side. What remains is that tree's full run, where I read the lines of emoji-layers, and its landing by the coordinator.
- 2026-12-23T20:08Z checked: The renderer's pin holds the change
- 2026-12-23T20:08Z done
- 2026-12-23T20:09Z In the joint tree's full run (51420238207, arm64), with the renderer's pin that has the patch, the check emoji-layers passes: 2 of 2 lines, 1 second. The worst pixel is 1.1 of 255 from its color, 4 allowed.
  - No x86_64 result read. The last Done when item is ticked when the tree is on main.

## Result

On main in d84f1af5c, with the renderer's new pin: a font of colored layers keeps its colors at soft edges, on white and on black; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
