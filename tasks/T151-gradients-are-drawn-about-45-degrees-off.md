---
id: T151
title: Gradients are drawn about 45 degrees off
status: done
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

Found by the shadows agent (T142): a linear gradient is drawn about 45 degrees off. bg-linear-to-b runs from the top end corner to the bottom start corner, bg-linear-to-br runs straight down, bg-linear-to-r leans.

The style compiler hands over the right angle (180 for to-b), and no conformance case covers gradients, which is how it went unseen.

Probe pictures are under build/t142/grad/ in the main checkout.

## Done when

- [x] The cause found (the backend's conversion of the angle, or the renderer), with file and line
- [ ] Every direction (to-t, to-tr, to-r, to-br, to-b, to-bl, to-l, to-tl, and an arbitrary angle) draws as CSS defines it, in both painters, in left-to-right and right-to-left where the class is logical
- [x] Conformance cases for gradients against the reference browser, and a picture check;
  - existing uses of gradients in the components and prototypes looked at before and after, and any that had been tuned by eye to the wrong angle corrected
- [x] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:11Z assigned: look agent
- 2026-12-18T06:11Z started
- 2026-12-18T06:21Z Cause: ours. kit/crates/backend-rune/src/paint.rs:286 handed the core's angle, in degrees, to rune's El::linear_gradient, which takes radians (rune crates/rune/src/el/visuals/paint.rs:166-171).
  - So 180 drew as 180 rad = 233 degrees, and 135 as 175 degrees, which is why to-br went straight down. Fixed with to_radians().
  - The compilers also gain: rad and grad units, negative angles (-bg-linear-45 was an error), arbitrary directions, and the corner of a to-corner gradient.
  - CSS takes a corner's angle from the box's proportions, which the renderer cannot do yet, so a patch is proposed.
  - New entry 'Gradients: every direction' and test/gradients.mjs, against headless Chromium 159's drawing (fixture; Chromium is within 2 levels of CSS's formula). Before: 4/48 swatches match.
  - After: 40/48, and the remaining 8 are the 4 corners on the 2:1 box, in light and dark, KNOWN until the renderer takes a corner.
- 2026-12-18T06:29Z Proposed renderer patch kit/patches/rune/proposed/linear-gradient-to-corner.patch, written against the fork's tip 4ea5572 (not pushed, pin not moved).
  - It adds GradientGeometry::LinearToCorner and El::linear_gradient_to_corner, and resolves the angle as atan2(x*h, -y*w) in the paint build, where the box's size is known.
  - Proven on the build machine only: the diff applies unchanged on the pinned 5132c7e, and with kit's backend calling it, 'Gradients: every direction' matches Chromium on all 48 swatches at scale 1 and 2, the 8 KNOWN corner swatches included.
- 2026-12-18T06:40Z Before and after for every entry in components, prototypes and the canvas: 13 entries change, every one through bg-linear-to-br or bg-linear-to-r.
  - They are the Materials backdrop (5 entries and the blur frame cost), the Desktop prototype's wallpaper (3), the window frame's desktop, and Motion's loops and popup.
  - None was tuned to an angle: all use named directions. The to-br ones were drawn top to bottom before and now run diagonally, as named.
  - Side-by-side pictures in build/t151/compare. The RTL part of the brief does not apply: Tailwind has only physical gradient directions, and kit cannot lay out right to left yet (Q86).
  - Also: Rune mirrors a linear gradient in a right-to-left container (rune el/direction.rs:236-240).
  - That would be wrong for these physical classes once kit has RTL, so the backend will need to keep them physical then.
- 2026-12-18T06:44Z Local checks before merging main: style unit 25/25, components unit 18/18, cargo tests for core, style-resolve and macros pass, style conformance 627/627 lines and 17 components, typecheck clean. snapshots.sh: gradients 40 PASS and 8 KNOWN at both scales;
  - one other failure, checks.control-sizes (text 0.01 pt off centre in 'Search, C small'), an entry whose pixels my change does not touch (identical before and after).
  - Merged origin/main (one conflict in snapshots.sh, both lines kept) as 7c3d8520 and pushed kit/t151.
- 2026-12-18T06:45Z Paused for T155 (the owner's, ahead). kit/t151 is pushed at 7c3d8520 (origin/main merged in); its workflow run is waited on in the background, and its result goes in this log.
- 2026-12-18T07:00Z Workflow run 50242355457 on 7c3d8520 (kit/t151, origin/main merged): passed, every arm64 job and macOS; x86_64 green but for conformance, still running when read.
  - Finished on my side for the coordinator to read.
- 2026-12-18T07:10Z Landed on main as 6f066d74 (signed) on run 50242355457, read by the coordinator (16 of 16). One conflict in the patches README resolved keeping the line that lists both proposed patches.
  - The entry 'Gradients: every direction' rendered with the Mac's GPU painter and looked at: the named directions and the angles point where they say.
  - The corner directions on a box that is not square stay known (8), waiting on the proposed renderer patch, which the coordinator has not read yet.
- 2026-12-18T07:32Z checked: The cause found (the backend's conversion of the angle, or the renderer), with file and line
- 2026-12-18T07:32Z checked: Conformance cases for gradients against the reference browser, and a picture check;
  - existing uses of gradients in the components and prototypes looked at before and after, and any that had been tuned by eye to the wrong angle corrected
- 2026-12-18T07:32Z checked: The workflow run read by the coordinator; landed on main
- 2026-12-18T07:32Z main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator.
  - Left open on purpose: the eight directions toward a corner of a box that is not square need the proposed renderer patch, which the coordinator has yet to review and push to the fork.
- 2026-12-18T07:34Z The proposed renderer patch reviewed by the coordinator (the five places that handle a gradient's kind are all covered; the angle atan2(x h, -y w) checked by hand: for a box twice as wide as tall, to bottom right is 153.4 degrees, not the 116.6 the patch's note says, which is the angle of a line pointing at the corner; the code is right, the note's number is wrong)
  - and pushed to the fork as f3484354 on top of 94b58ee9.
  - Not compiled at that tip by the coordinator: the agent proved the same diff on 5132c7ee.
  - Kit's side (the pin, the backend's call, the core's corner field, the KNOWN marks) goes with the next branch that moves the pin.
- 2026-12-18T09:32Z Kit side carried on kit/t168 (f19f80b3): the backend calls linear_gradient_to_corner when the core's gradient names a corner;
  - the 8 KNOWN marks are gone from gradients.mjs and all 96 swatch checks pass at the pin 950b7f0a; the patch note moved to the README's list at 153.4 degrees for a 2:1 box.
  - Run 50265376461.
- 2026-12-18T11:41Z done

## Result

Landed with T168 (a451ef62): the gradient corner fix is in the pin.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
