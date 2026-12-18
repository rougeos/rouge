---
id: T101
title: Cursors: a set of our own, drawn in SVG
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-18T00:22Z
parent: T093
---

## Goal

The owner found the open cursor sets outdated beside macOS's (2026-12-17) and asked whether we could draw our own in SVG and render it, "inspired by the more rounded nature of Apple's, and with the accent color for the spinners". First a draft for the direction: the core kinds (arrow, pointing hand, I-beam, the grab pair, two resize arrows, not-allowed, copy, crosshair, and the two busy cursors animated in the accent) in two or three drawing directions, shown on the private review page beside macOS's and the open sets, with try-it pads. The drawings are ours (MIT like the rest), drawn from scratch: rounded and modern, never traced or copied from Apple's artwork. Once the owner picks a direction, all 36 kinds are drawn, and the build renders them to Xcursor files at 24, 36 and 48 px and ships the SVGs for compositors that draw them.

## Done when

- [ ] A draft of the core kinds in two or three directions is on the review page, with the sources as SVG under kit/design/cursors/ and a script that renders them at 1x, 1.5x and 2x.
- [ ] The owner has picked a direction (inbox).
- [ ] All 36 kinds drawn in the picked direction, hot spots set, busy cursors animated, rendered at 24, 36 and 48 px; the page shows the full set.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z Handed to the cursor review's agent with the owner's words: two or three drawing directions for the core kinds, spinners in the accent as one substitutable color, drawn from scratch (not traced from Apple's), rendered at 1x, 1.5x and 2x onto the private review page beside macOS's. Branch kit/t101.
- 2026-12-17T23:26Z Three SVG drafts (A soft, B crisp, C round; 12 kinds each) in kit/design/cursors/ours/, drawn by ours/draw.mjs; accent read from theme.css and substituted at build; shown on the page in build/t093-page beside macOS, with spinners in three accents. Pushed db5fbe7 to kit/t101; waiting on CI.
- 2026-12-17T23:38Z Coordinator looked at the three drafts enlarged: the arrow of draft A is close; the hands of all three read as a mitten with a stick for a finger and are sent back for a redraw from real finger shapes, judged at true 24 px size. The private page was refreshed as it stands (18 open sets in three groups, macOS, the three drafts), and the owner told plainly that the hands are not there yet.
- 2026-12-17T23:41Z Hands redrawn after coordinator review: each finger a separate 3 pt capsule with its own edge, drawn back to front (white gaps when filled, black lines when outlined); index as wide as the others; thumb with a joint behind the palm; clean wrist cut; sides on whole points at 1x. C's edge 2 -> 1.5 pt. Sheets for the coordinator: build/t101/hands-2x-enlarged.png and hands-1x-enlarged.png (rows: A filled, A outlined, C outlined; light and dark; enlarged plus true 1x and 2x). Page not rebuilt yet, as asked. Pushed d4de09a to kit/t101. First run 50182936242: build, unit, pictures green on both arches; conformance and behaviour still running when superseded by the push.
- 2026-12-18T00:07Z CI run 50185963972 on 2ba2171 (kit/t101) passed: build, unit, pictures, conformance and behaviour, on arm64 and x86_64. Not marking done; the coordinator chooses the hand direction from build/t101/hands-*.png.
- 2026-12-18T00:10Z Owner, 2026-12-17, after the second round: "ours looks very messy right now. I wanted something a little more rounded for the sharp edges of cursors, but the hands look very amateurish. Can you get Astra to take a shot at it? Maybe take inspiration from the Windows hands: more modern than the old school gloves." The coordinator started Codex on the arrow and the three hands (free-form paths on the 24 pt box, judged at 24 px from its own renders), in a scratch folder that names nothing of the project; the first agent stops iterating on its hands and prepares the page for one clean direction.
- 2026-12-18T00:11Z Build and page now take one direction for ours (drafts A/B/C removed) plus hand-drawn kinds: ours/drawn/<kind>.svg or --ours-drawn DIR, viewBox 0 0 24 24, hot spot in data-hot="x y" (data-delay for frames); generated kinds fill the rest, spinner and accent unchanged. Tested on a sample folder into build/t101/page-test (hot spots scale correctly, no console errors). build/t093-page not rebuilt, as asked. Pushed to kit/t101.
- 2026-12-18T00:13Z Owner, 2026-12-17: "for our own DE, we can just use SVG cursors everywhere, and even beyond that: not use limited framerate animations. We could use real SVG animations for the spinners for example so that they render at 120hz on supported screens. We also don't need to allow apps to override cursors." Recorded as Q98 with the coordinator's reading and three points to settle (bitmap files still built for programs outside the cursor-shape protocol; hiding the pointer and pictures for drawing apps; the animation declared in the drawing and evaluated by our renderer). For the drawing work it means: the SVG is the shipped form, drawn for any scale, still fitted to whole pixels at 1x.
- 2026-12-18T00:17Z D83 (owner, 2026-12-17) settles the form: vector cursors drawn by the compositor, moving ones animated by our renderer at the display's rate, apps choosing a kind and supplying a picture only for a non-standard cursor; the compositor's part is T106, the recognisable bitmap set is Q98.
- 2026-12-18T00:18Z Codex drew the arrow and the three hands (nine passes on its own renders): one continuous outline per hand, white fill, 1.1 px near-black outline with a thin white edge outside, no shadow; the arrow black with a 1 px white edge and slightly rounded corners. The coordinator looked at them enlarged and at true size on light and dark: a clear step up; the outline is on the heavy side and the open hand's last two fingers crowd at 24 px. Sources copied to build/t101/astra/; the first agent wires them into the page as the single draft of ours.
- 2026-12-18T00:20Z Wired in the hand-drawn arrow, pointer, grab, grabbing (kit/design/cursors/ours/drawn/). Generated kinds restyled to match: no shadow, 1 pt white edge, copy/progress use the drawn arrow at 85%, not-allowed and wait made smaller; generated hands removed. Note: drawing rules as ours and a D83 paragraph. build/t093-page rebuilt with macOS and Windows rows (69 sprites, 4.0 MB; headless light/dark: no console errors, all files 200). Pushed to kit/t101; CI run not read yet.
- 2026-12-18T00:22Z The review page now shows one draft of ours: the drawn arrow and three hands, and the generated text, crosshair, resizes, not-allowed, copy and busy cursors restyled to the same edge (no shadow). The coordinator viewed the sheet beside the macOS and Windows rows at 2x: arrow and hands hold up; the resizes, not-allowed and the spinner are heavier and plainer than the hands and are the next to redraw. Branch kit/t101 at 9f29ed2, its run 50191395849 in progress, not read yet.
