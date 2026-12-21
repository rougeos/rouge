---
id: T168
title: Windows: the edge lines part in the middle of a rounded corner
status: done
owner: corners agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "Windows have a rounded corner problem. Zoom on one and take screenshots to see the problem. The multiple borders collapse in the middle of the circle."

Seen by the coordinator in the Mac GPU renderer's pictures, magnified:
- along the straight edges the window's light hairline and the dark outline outside it (dark) run side by side at an even width;
- around the corner they do not follow the same curve, so in the middle of the arc the dark outline swells to several times its width and the light hairline thins and dims (in light, the hairline thins in the middle of the arc too).

## Done when

- [ ] The cause named with numbers: which of the window's layers (the frame's fill and clip, its hairline ring, the shadow's outline and its blurred layers, the content card's ring) is drawn on which curve at a continuous corner, on the software painter and on the GPU painter, and where they part
- [ ] Every layer of a window's edge follows one family of curves: at any point of the corner each line is as wide as on the straight edge and as far from the next, at scale 1, 2 and 3, in light and dark, active and inactive;
  - the same holds for the content card and for any other component that stacks a ring or an outline on a continuous corner (found by looking, listed)
- [ ] A check that measures the widths of the lines along the corner's arc against the straight edge, so it cannot come back; magnified before and after pictures at scale 2 and 8
- [ ] The workflow run read by the coordinator; landed on main; a window's corner looked at magnified from the Mac's GPU renderer

## Log

- 2026-12-18T07:16Z started
- 2026-12-18T07:23Z Cause found (renderer).
  - Rune draws a box's outer shadows on circular corners even when the box has continuous ones (runtime/paint/shadow.rs, 'shadows keep circular corners'):
  - the dark mode outline (spread 1, no blur) is a ring between a circle of radius 18 and one of 19 around the grown box, while the window's fill, clip and 0.5 pt hairline follow the continuous curve (superellipse, reach 22.5).
  - Along the corner's normal the visible outline is, at curve parameter 0/22.5/45/67.5/90 deg: 1.00/0.86/0.46/0.86/1.00 pt analytically;
  - measured on the software painter at scale 3 and on the Mac GPU picture at scale 8 the same (about 3 of 8 device px at 45 deg).
  - Near the ends of the arc (where the circle is still straight) the ring stands off the fill by up to 0.13 pt.
  - The hairline and the card's ring are on the continuous curve on both painters (same instance as the fill).
  - Blurred layers are also circular (analytic Gaussian shader is circular only); their offset from the curve is at most 0.54 pt under a blur of 2 pt or more.
  - Fix: crisp shadows take the box's own corner shape, grown by the spread (radius r+spread, continuous): within 3% of a true offset at every point.
  - Building the module against the patched fork in the build machine now.
- 2026-12-18T08:46Z Patch written: kit/patches/rune/proposed/crisp-shadow-continuous-corners.patch (worktree of branch kit/t168, not pushed yet), against fork tip f3484354 (shadow.rs and shadow_tests.rs are byte-identical there and at 94b58ee9; dry-run applies).
  - Crisp shadows (ring and offset copy, blur 0) take the box's own corner shape grown by the spread (continuous r+spread), within 3% of a true offset;
  - blurred shadows stay circular (at most 0.54 pt off the curve at r=18, under blurs of 2 pt or more).
  - Proven with the module built against 94b58ee9+patch in the build machine: new check test/window-edge.mjs (entry 'Window corners: edge lines'), outline width within 0.15 device px of the straight edges at scale 1/2/3 light and dark with the patch;
  - 0.59/1.06/1.37 px against 1/2/3 at the corner's middle without. Unit test in the patch not compiled (renderer suite rule).
  - Next: survey of other components, before/after pictures, then merge main and wait for the new pin.
- 2026-12-18T08:47Z Coordinator: the patch read against the fork's code (push_shadow's crisp branch; the ring goes through bands::push_ring, which takes its extent from the same radii) and applied to the fork as da7da3d45;
  - with it the CPU painter's presentation feedback from T173 as 950b7f0a4. Fork tip 950b7f0a4c… pushed to patched (fast-forward).
  - Not compiled at that tip by the coordinator: each patch was built by its agent on the pinned commit, and they touch different files (paint, window). The branch kit/t168 moves the pin to it.
- 2026-12-18T08:49Z Fork tip 950b7f0a pinned on kit/t168 (4aeff410: pin, lock, check window-edge.mjs in the picture suite, both patch notes moved to the README; f19f80b3: the gradients' kit side, backend calls linear_gradient_to_corner, KNOWN marks gone). origin/main merged (53857119).
  - Check on the software painter with 94b58ee9+patch: all 18 PASS; at 94b58ee9 the 6 outline checks FAIL (0.59/1.06/1.37 px against 1/2/3 in the corner's middle), hairlines PASS both.
  - Waiting for T173 on main; snapshots before/after of components and prototypes running for the survey.
- 2026-12-18T09:07Z Targeted runs at the new pin (module built from this branch at 950b7f0a, build machine): picture suite clean, window-edge 18/18, gradients 96/96 (48 swatches at scale 1 and 2, the 8 former KNOWN included);
  - behaviour parts desktop, prototypes, prototypes-settled 231 PASS, 0 FAIL (blur-keep same pixels 10 of 10, cheaper).
  - One picture check (a taskbar button's label centring, measured on ink over the wallpaper gradient) flipped by a one-level change of the gradient toward a corner: put in NOT_HELD with the reason.
  - Survey: dark menus, context menu, submenu, menu bar, popover, select, dialog, tooltip, segmented control, switch thumb, focus ring, toolbar, joined buttons,
  - window frames, Files and Messages windows change by tens to hundreds of pixels at their corners' outline (dark only; in light the slider knob's 0.5 px ring);
  - magnified before/after in build/t168/survey. Waiting for T173 on main before the push.
- 2026-12-18T09:32Z Merged origin/main with T173 (45e0bad4); T173's patch note moved to the README's list (proposed/ holds only the Vulkan fix).
  - Targeted at 950b7f0a with the module rebuilt from this tree: pictures clean (window-edge 18/18, gradients 96/96);
  - behaviour desktop, prototypes, prototypes-settled: present answered display on 77 of 77 calls, blur-keep same pixels 10 of 10 (shown display). blur-keep.cheaper and settled.files.new-folder failed once on a machine at load 16 and passed on re-run (cheaper 114.9 against 158.3 ms).
  - Pushed 45e0bad4 (unmarked by mistake; it is the whole branch): run 50265376461.
- 2026-12-18T09:44Z Landed on main as a451ef62, with the canvas cleanup before it (7342c06e);
  - one conflict between the two in the picture checks' not-held list, resolved by the coordinator (the taskbar line kept, the removed candidates line dropped).
  - Branch run 50265376461 read: every arm64 job and macOS green. The fork's commit 950b7f0a is tagged pin-2026-12-18b.
  - The Mac module is rebuilding;
  - the coordinator looks at a window corner, a menu and the segmented control magnified on the GPU renderer before the task is marked done, and reads main's run for the combination.
- 2026-12-18T10:12Z Main's run 50269128083 on the landing commit: every job green on both architectures and macOS except arm64 conformance, which failed on canvas.switch alone (a code example entry late on its first switch, T190; x86_64 passed that check this time).
  - Nothing of the corner fix or the pin move failed: the picture suite with window-edge and gradients, both behaviour shards and the macOS compile passed.
  - Looked at on the Mac's GPU renderer at scale 3 by the coordinator: the window's outline and inner hairline keep an even thickness through the corner;
  - a menu and the segmented control's selected segment too.
- 2026-12-18T11:41Z done

## Result

Landed as a451ef62: a window's outline follows its continuous corners; looked at on the Mac's renderer at scale 3.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
