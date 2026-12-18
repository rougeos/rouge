---
id: T182
title: Window animations: the backdrop blur stays on while the window animates
status: in-progress
owner: window animation agent
area: kit
created: 2026-12-18
updated: 2026-12-18T10:38Z
parent: T146
---

## Goal

The owner, 2026-12-18, after trying the window animations page on the Mac: "Window animation: the blur isn't active during the animation. That's a problem." While a translucent window opens or closes (a turn in depth, a scale, an opacity change), its backdrop blur is not drawn: the window shows the wallpaper sharp through its chrome and the blur comes back when the animation rests. The page does not switch the material off itself. Wanted: the material stays blurred through the whole animation, on the GPU painter first (the owner's Mac), and on the software painter too.

## Done when

- [ ] The cause found and written down: which of the animation's properties drops the blur (a turn in depth, a scale, an opacity below one, the presence transition, the perspective), on which painter, and where in the renderer or the backend it is decided; shown in pictures of a held intermediate frame on the GPU painter (the macOS test VM)
- [ ] Fixed: the backdrop blur is drawn at every frame of every animation on the page, with the blurred backdrop following the window's transformed shape; a renderer change comes to the coordinator as a patch file against the fork's tip, with what it costs per frame measured
- [ ] A check holds it: at a held point of the opening and of the closing, the chrome's pixels are the blurred wallpaper's and not the sharp one's, light and dark; on the GPU painter in the macOS test VM, and on the software painter where it can draw the animation
- [ ] The workflow run read by the coordinator; landed on main; a held intermediate frame looked at from the Mac's GPU renderer by the coordinator before the owner is told

## Log

- 2026-12-18T09:12Z started
- 2026-12-18T09:26Z Cause, proven on the GPU painter (macOS VM, renderer at 950b7f0a): the renderer draws an element that has a 3D turn, a scale along one axis, or a descendant under an opacity below 1 as an isolated layer, off screen, before the frame's main pass; a backdrop blur inside such a layer samples what that layer has drawn so far (empty), so the chrome shows its tint over the sharp wallpaper. Intended renderer behavior, written in El::backdrop_blur's doc ('Inside an ancestor drawn as one layer ... the backdrop is what that layer has drawn so far, matching CSS's Backdrop Root'); layers are encoded in Renderer::encode_layers_timed_for_rects_impl (rune-render layers/encode.rs) before the root pass. Probe (frosted panel over 4 pt stripes, contrast of the panel 4 pt apart; 0 = fully blurred, light/dark): rest 0.000/0.000; ancestor opacity 0.7 0.431/0.518 (sharp); own opacity 0.7 0.129/0.153 (blur kept, faded with it); uniform scale 0.9 0.000 (kept: no layer); scaleY 0.9 0.188/0.310 (lost); rotateX 10 with perspective, on an ancestor or on the panel itself, 0.188/0.310 (lost); perspective alone 0.000; offset 0.000. The page's held opening at 0.5 (top first) shows the sidebar's tiles sharp through the chrome, blurred again at rest. The page sets no presence transition (presence is opt-in in the backend), so that wrapper is not involved.
- 2026-12-18T09:47Z GPU renderer patch (see-through backdrop blur) written against the fork tip 950b7f0a; type-checks on Linux; built into the native module in the macOS VM. Probe on the GPU painter after (contrast light/dark, 0 = blurred): ancestor scaleY 0.9 0.188/0.310 -> 0/0; ancestor and own rotateX 0.188/0.310 -> 0/0; ancestor opacity 0.7 0.431/0.518 -> 0.298/0.302 (the blurred panel at 70% over the sharp stripes, as CSS draws it); rest, uniform scale, offset, perspective unchanged at 0. Held frames of the page (top opening at 0.5 dark, fade opening at 0.5 light, closing at 0.5) show the chrome blurred while it turns and fades. Next: the software painter, cost, the check.
- 2026-12-18T10:00Z Software painter fix (same patch, cpu_boot): a layer drawn apart only because it fades and holds a backdrop blur now paints the window behind it into its target, and its blurs read the layer's pixels over that. Probe on Linux's software painter: ancestor opacity 0.7 0.431/0.518 -> 0.302/0.302, equal to the GPU's. ScaleY and rotateX stay unblurred there: that painter does not draw those turns at all and draws the layer flat without its blurs (T156), so they are a GAP on it, never on the GPU.
- 2026-12-18T10:38Z Check written (apps/prototypes/test/window-motion.mjs, blurred-*): held top opening 0.3, top closing 0.15, fade opening 0.5, fade closing 0.1, light and dark; how much of the sharp wallpaper's detail shows through the sidebar (regression of the over-picture minus over-plain frame's fine detail on the wallpaper's), at most 1 - opacity + 0.03. GPU painter, macOS VM, live canvas (new --live option): before the patch all 8 fail (fade opening 16%/14% against 9%, top opening 11%/8% against 3%, closings 29-36% against 26-31%); after, all 8 pass (fade opening 7%, top opening 1%/0%, top closing 29%, fade closing 23%, i.e. 1 - opacity). Software painter, Linux headless: fade 4 fail before, pass after (7% and 23%); top is a GAP there (T156). Until the pin carries the patch the 8 are listed as GAP naming the patch, so the run stays green and the pin move must drop them. The VM's live canvas also fails held-0.5, held-1 and tilt-drawn before and after alike: silhouette() compares to the PLAIN constant, which a screen's colour profile shifts (not this task's).
