---
id: T1123
title: Blur: a window or a panel keeps its blur while it fades, tilts or grows (lost at the renderer's move)
status: in-progress
owner: t530-blur
area: kit
created: 2026-12-24
updated: 2026-12-24T00:37Z
parent: T146
---

## Goal

What is behind a see-through window is not blurred while that window fades, tilts or grows. The wallpaper shows sharp through it until the motion ends.

The owner, 2026-12-18, on the window animation page: "Window animation: the blur isn't active during the animation. That's a problem."

T182 repaired it that day. The repair was set aside when the renderer was moved to its new version on 2026-12-21, "checked by hand", and no task was made to bring it back. T1116's agent found it on 2026-12-24 while drawing the page again.

The change (`752c5e70` on our fork) is about 900 lines in the renderer's layers. Upstream has rewritten that part since, so it is read again first, and written anew if that is simpler.

The software painter never had it. On our desktop the blur behind a window is the compositor's, so this is about what an app blurs inside its own surfaces, and about macOS.

## Done when

- [ ] The renderer's change is on today's pin as a patch under kit/patches/rune/proposed, with its cost measured on a card and without one
- [ ] A check fails without it: part way through a fade, a tilt and a scale, what is behind is blurred, in light and dark, on macOS where the hosted runner has a GPU
- [ ] Every other place of ours that fades with a blur in it is named and looked at: menus, popovers, the notification column, the launcher, Quick Look
- [ ] The canvas page of T1116 draws the blur in the window again, and its stand-in is gone

## Log

- 2026-12-24T00:03Z assigned: t530-blur
- 2026-12-24T00:04Z started
- 2026-12-24T00:08Z Step 1, what upstream does now, read at today's pin: still by design. A blur inside a layer drawn off screen (an ancestor's opacity below 1, a tilt, a scale along one axis) reads only what that layer has drawn so far. Their split into two crates moved the code; it did not change this.
  - Port or write anew: anew. The old change (752c5e70) held the whole layer back until the frame's own pass, copied what is behind into a texture of its own and drew it under the layer; most of its 900 lines, and every fault its reviews found, come from holding layers back.
  - The new way leaves the layers as they are. Just before a layer is laid down in the frame, the blur of what is behind it is drawn there first, in the blur's own shape and through the layer's own tilt. Its strength at each pixel is worked out from the layer's finished picture, so that the two together give the same colors as a blur inside the window would: with opacity a and the layer's own coverage t, a(1-t)/(1-at).
  - What that buys: no layer is ever held back, so none can be missing for a frame; no extra texture; if the pass cannot be split, the picture is today's. It uses the blur's own steps, one more round of them for each such layer.
  - Not in it, as before: the software painter.
- 2026-12-24T00:21Z Written, not yet compiled: the new form, drawn as the layer is laid down (kit/patches/rune/proposed/backdrop-blur-behind-layers.patch on kit/t1123-blur-through, about 760 lines, most of them one new file).
  - The two cases asked about, thought through before writing:
  - Two such layers over each other: the blur is drawn at the upper layer's own place in the pass, after the lower one was laid down, so it reads the lower one as it stands in that frame.
  - A blur in a layer in a layer: one blur is drawn for each layer around it, in the pass that layer is laid down in. An inner one is skipped when the outer layer has drawn nothing behind it.
  - Started: two hosted Linux trials with the GPU painter over the software driver, as main draws it and with the patch, and one hosted macOS trial that builds the module with the patch and tries that runner's GPU once.
- 2026-12-24T00:28Z Seen to fail at today's pin, on both kinds of GPU:
  - Hosted Linux, the GPU painter over the software driver (gh-51472218790): all eight window-motion.blurred-* checks fail. For example, 17% of the sharp wallpaper's detail shows through the sidebar part way through a fade, where 9% is the most when blurred.
  - A real card, off screen (main's kept module, main's page held at five points): the wallpaper's squares show through the sidebar with sharp edges.
  - window-motion.tilt-drawn fails there too (the bottom edge 40.0 points narrower, 45.6 expected, 4 allowed). It is about the tilt's shape and not about the blur, and no run had this check on the GPU painter before. I look at it after the blur.
  - The patch's first build had two errors, both mended; its second trials are running, with a check of its own that compares held groups pixel by pixel (blur-layers).
- 2026-12-24T00:37Z The patch builds on Linux and macOS (gh-51473102708; run 51473109053), but its first form changed no picture: it refused a layer whose own clip has rounded corners, and the page's desktop has them.
  - Mended: the layer's clip is part of its strength, as it is where the layer is laid down, and clips met on the way out are carried. Second trials are running.
  - A finding on the hosted macOS runner: with RUNE_CPU_FIRST=off, kit-canvas snapshot draws there with the GPU painter (the held window is tilted, which the software painter never draws), and it shows the fault. So kit/docs/ci.md's line, that its GPU refuses the renderer's shaders, does not hold for off-screen pictures. I correct it with the check.
