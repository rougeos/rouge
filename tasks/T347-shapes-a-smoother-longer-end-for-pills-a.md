---
id: T347
title: Shapes: a smoother, longer end for pills (a corner's smoothing)
status: done
owner: pill shape agent
area: kit
created: 2026-12-21
updated: 2026-12-22T11:18Z
preview: canvas kit/t347-pill-ends: Pill ends (compare)
---

## Goal

The owner, 2026-12-21T12:22Z, in the system overlays round (T344), after settling the motion:

"I'm not fully satisfied with the shape of the pill though, the rounded corners are still too sharp (nor enough curvature continuity), and they could be a little more elongated."

Today a fully rounded continuous corner draws each end of a pill as one curve whose run along the straight edge is at most half the pill's height; nothing in the framework sets how far the curve runs or how smooth it is.

To do: find the smallest change that lets an element's rounded end run further along its edge with continuous curvature (a longer, smoother capsule end), as a style value a developer writes and the owner can tune live; show it on the overlay pill and the now-playing pill in a design round, beside today's end.

It needs a change to the renderer, as a commit on our fork. The liquid pill's own shape is kept in step.

## Thread

- 2026-12-21T12:58Z agent, iteration 1: Pill ends: today's end beside a longer, smoother one, on the overlay's pill (232 × 44) and the now-playing pill in the bar (200 × 28), at 1× and at 2× (or 4×), with both outlines drawn over each other (today grey, new blue).
  - Look at where each end leaves the straight edge. The new end starts at smoothing 0.5: it runs 1.5 times the half height along the edge (33 pt instead of 22 on the overlay's pill) and its curvature grows from nothing there, while the tip stays as round as a half circle. Smoothing moves both together (length 1 + s, exponent 2 + 2s); switch Controls to 'Length and exponent apart' to set the length and how gently it leaves the edge on their own. Presets: Half circle, Moderate (0.5), Strong (1.0). Every knob is live, no rebuild; light and dark from the canvas's switch.
  - your turn: which end looks right (a preset, or the values you settle on with the knobs), or what to change
- 2026-12-22T08:36Z owner: Let's go with 0.25 for the bigger black pills. Let's keep what we had before for the rest.
- 2026-12-22T08:36Z agent, state: seen
- 2026-12-22T08:36Z agent, state: Settled: smoothing 0.25 on the bar's black pills, today's end for every other pill. Handed to the coordinator for the next step.

## Done when

- [x] A short note: how corners are drawn today (where, with which exponents), what the established models are for a smoother, longer corner, and the smallest change proposed, with its cost
- [x] A canvas entry shows a pill with live controls for the end's length and smoothing, beside today's end, at 1x and 2x, light and dark; previewed from this task
- [x] The owner has chosen the values; their words are in the log
- [x] After the owner's word: the style value's name agreed with the coordinator, checks (pictures at both scales, the resolver and conformance lines), the fork commit with its note and proving check, the workflow run, landed; the overlay and now-playing pills use it

## Log

- 2026-12-21T12:24Z started
- 2026-12-21T12:30Z Phase 0 note written: kit/docs/proposals/pill-ends.md on kit/t347-pill-ends.
  - Today: sd_continuous in every draw and clip path; a pill's end is a superellipse of the half height, n = 2.14, its run clamped to the half height everywhere.
  - Measured along the curve, today's curvature climbs from zero to 0.9 of the circle's within the last few percent: the jump the owner sees.
  - Proposed: one value, the corner smoothing s (0 to 1): each end |x/(L m)|^nx + |y/m|^2 = 1 with L = 1 + s and nx = 2 + 2s; the tip keeps the half circle's curvature, the curvature falls smoothly to zero at the edge.
  - Carried as a tagged pill radius (no new instance field); absent, nothing moves.
- 2026-12-21T12:30Z checked: A short note: how corners are drawn today (where, with which exponents), what the established models are for a smoother, longer corner, and the smallest change proposed, with its cost
- 2026-12-21T12:30Z The coordinator's rulings on the note: one value, corner-smoothing-* (style key cornerSmoothing) for the round, final name in phase 2; run and exponent as separate knobs, linked by default.
  - The tagged radius is accepted for the round only, marked not final; for phase 2 the note weighs an explicit carrier and reads upstream's head.
  - Before the first iteration: off-screen pictures of entries with continuous corners and pills from this worktree's module and from main's, compared byte for byte.
  - No Metal library is regenerated.
- 2026-12-21T12:36Z Renderer change written in a local clone of the fork (not pushed): the decode in every copy of the corner function, the El's pill_end, the paint sites for fill, border, crisp shadow and the rounded clips.
  - Kit: cornerSmoothing in kit-core's style (a number s, or [run, exponent] for the round), passed to the renderer in backend-rune only.
  - Building this worktree's native module against the local clone with build-mac's KIT_RUNE_PATCH (a Cargo path override for that build only; Cargo.lock is put back after, nothing of it is committed).
- 2026-12-21T12:51Z The study's note is written (kit/docs/proposals/pill-ends.md on the branch): today's end is nearly a circle, its curvature rising to full within the last few percent; proposed, one corner smoothing value for pills (a longer run along the edge, curvature falling to zero where it meets it).
  - The round's renderer patch (20 files, not final) is read by the coordinator and pushed to the fork on a branch of its own (round-pill-ends, d3689185, tag round-pill-ends-1), never under the commits main pins. Its carrier (the value held inside a tagged radius) is accepted for the round only; an explicit carrier is weighed before phase 2.
- 2026-12-21T12:52Z The coordinator pushed the round's renderer commit on a branch of the fork of its own (round-pill-ends, d3689185, tag round-pill-ends-1); kit/t347-pill-ends is pinned to it (85037ed5), the local path override dropped.
  - The build-mac fix (a local renderer override now patches every renderer crate kit pins) is its own commit, d736d759.
  - Building the module from the pin alone, the way Open Preview does (about 8 minutes).
- 2026-12-21T12:58Z preview: canvas kit/t347-pill-ends: Pill ends (compare)
- 2026-12-21T12:58Z Checked before iteration 1:
  - The module builds from the pin alone, the way Open Preview does (KIT_ADDON_REUSE=1 build-mac: 4 min 49 s), and a second run reports it current.
  - Absent, nothing moves: 11 entries with continuous corners, pills and shadows (Corners, Shadow tokens, Switch, Switch in a settings list, Slider sizes, the window frame's four, Window shadows, Windows on a desktop), light and dark, drawn off screen with this branch's module and with main's module at the same JS: 22 of 22 pictures byte-identical at scale 2, and 22 of 22 at scale 1.
  - The entry Pill ends (compare) draws off screen in light and dark at scale 2 (looked at: the new end runs 33 pt on the overlay's pill against today's 22, its outline over today's shows the longer, gentler start).
  - The entry shows fills, borders and outlines only: nothing that needs what the round's patch leaves to phase 2 (focus rings, backdrop blur, materials, composites).
- 2026-12-21T12:58Z checked: A canvas entry shows a pill with live controls for the end's length and smoothing, beside today's end, at 1x and 2x, light and dark; previewed from this task
- 2026-12-21T13:02Z The entry's second section, Other pills with this end (d2a295c3, local), on the coordinator's word:
  - stand-ins of the pill button (regular, large), the switch's track and thumb, the slider's track, the list badge (one and three digits) and a 40 by 16 pt short pill, at their real sizes, today's end beside the new one, outlines at 4x;
  - a Show switch (All, the bar's pills, other pills);
  - checked off screen at 2x, light and dark: every stand-in draws; a pill shorter than 1 + s times its height loses its straight edge, and the one-digit badge is no longer a circle under the new end.
  - Waiting for the owner's reaction to iteration 1 before posting it as iteration 2.
- 2026-12-21T13:03Z Iteration 1 posted (12:58Z): the entry 'Pill ends (compare)' with live controls; existing corners byte-identical with the value absent (22 of 22 pictures at 1x and 2x).
  - Ready for iteration 2: the library's other pills at their real sizes with both ends (stand-ins: no component takes a style where its shape is drawn).
  - Found there: the end's run is held to half the width, so a short pill loses its straight edge, and a square badge stops being a circle (a rounded square).
  - Coordinator: a switch is added, kit side only, that holds a short pill's smoothing by its own shape, so a square stays a circle and the value grows evenly up to a pill twice as long as tall.
  - The question for the owner in that iteration: this end for every pill, or only the bar's.
- 2026-12-21T13:04Z The Short pills switch, on the coordinator's word (41d3b676, local):
  - eased to a circle, the default: a shape's smoothing is held by its own proportion, s_eff = min(s, long side / short side - 1), with the length and the exponent brought down together;
  - as given: the end as set, held to half the width;
  - done in the entry's stand-ins only for the round: the backend does not know an element's size where it sets the end; the renderer's continuous_radius does, so phase 2 would ease there;
  - checked off screen at 2x: eased, the one-digit badge is a true circle and the thumb gets length 1.38 and exponent 2.75 at s = 0.5.
- 2026-12-22T08:36Z The owner settled the round in the thread, 2026-12-22T08:36Z:
  - "Let's go with 0.25 for the bigger black pills. Let's keep what we had before for the rest."
  - The values: cornerSmoothing 0.25 (length 1.25 times the half height, exponent 2.5 at the edge) on the bar's black pills: the overlay's pill (232 by 44 pt) and the now-playing pill (200 by 28 pt).
  - Every other pill keeps today's end, so the Short pills easing is not needed.
  - The answer to 'every pill or only the bar's pills' is: only the bar's pills. The explicit carrier question stays for phase 2.
  - The entry now starts at 0.25 (commit on the branch, local). Phase 2 waits for the coordinator's word.
- 2026-12-22T08:36Z checked: The owner has chosen the values; their words are in the log
- 2026-12-22T08:36Z The owner settled the round in the thread (2026-12-22T08:36Z): 'Let's go with 0.25 for the bigger black pills. Let's keep what we had before for the rest.'
  - So: the longer, smoother end at 0.25 on the bar's black pills only (the overlay's and the now-playing one); every other pill keeps today's end.
  - The coordinator's rulings for phase 2: the style value keeps the name corner-smoothing-* (style key cornerSmoothing), and the 0.25 lives once, as a theme value named for its place (bar-pill), so the two pills cannot drift apart. The renderer's change is a patch on our fork, above the two that went on tonight; it lands after them.
- 2026-12-22T08:37Z Phase 2 started on the coordinator's word (2026-12-22T08:36Z):
  - the utility corner-smoothing-* with one theme value, bar-pill (0.25), on the overlay's pill and the now-playing pill; other pills untouched;
  - the renderer patch rebased on the fork's pin-2026-12-22f;
  - checks: the two pills' pictures, zero difference elsewhere, resolver and conformance lines, Rust's tiwi!;
  - merge origin/main first.
- 2026-12-22T08:50Z Phase 2: renderer change ported onto the fork's pin-2026-12-22f (28df50bc) in a local clone, not yet exported.
  - Every corner copy takes the tagged end: the three clip.wgsl, the light and video shaders, the CPU rasterizers (rune-cpu-boot, rune-ref, rune-light), one shared rune-paint module with its tests.
  - The occluder cull skips an element with the end; the residual-clip shortcut treats it as covering only the same end on the same box.
  - Kit side: corner-smoothing-* takes theme values only, one value bar-pill (0.25); the now-playing shape takes it; the entry shows today's end beside the bar's.
  - The Mac build's local-renderer switch read a fixed crate list from before the port; it now reads the list from kit/Cargo.toml.
- 2026-12-22T09:02Z Phase 2 renderer patch exported: kit/patches/rune/proposed/pill-ends.patch, against the fork's pin-2026-12-22f (28df50bc), 26 files, applies clean (git apply --check on a clean checkout of the pin).
  - Built on the Mac against a local clone with the patch (build-mac's local-renderer switch, kept out of commits).
  - pill-ends.mjs (new picture check) passes at scale 1 and 2, light and dark: the bar's pills within 0.08 to 0.20 pt of the exact end, where today's end is 1.2 to 3.7 pt away; the liquid scene's pill at rest matches the element's to 0.00 device px.
  - The liquid scene draws the same end from the same theme value (coordinator's answer, #1730).
  - Commit 34c43c32 on the branch, local, not pushed (the pin moves after the fork has the patch).
- 2026-12-22T09:08Z Start to first picture on the Mac (a one-entry canvas snapshot), main's module (de03c1af) against mine (28df50bc + the patch), alternated, 6 starts each.
  - Cold (a fresh pipeline cache each start): median 6.8 s main, 5.0 s mine (one main start took 35 s, the Mac being shared).
  - Warm: median 847 ms main, 856 ms mine; first entry 111 to 245 ms main, 130 to 287 ms mine.
  - No cost of the patch beyond the noise. The cold start itself (4 to 8 s for both) is the run-time shader compile with no pipeline cache, already there on main.
  - Building today's module (the pin without the patch) for the zero-difference comparison.
- 2026-12-22T09:43Z Zero-difference proof on the Mac: every snapshot folder (components, prototypes, Tasks, canvas; scale 1 and 2, light and dark; 1,132 pictures) with the patched module against today's (the same pin without the patch, the backend's call taken out and the liquid scene as before, temporary and not committed).
  - 1,100 identical byte for byte, 32 differ.
  - 24 are the change's own: Pill ends (compare), and the now-playing, overlay-from-the-bar, liquid stills and overlay-with-now-playing entries (largest channel difference 101 at an edge, 255 in the stills' magnified end).
  - 8 are run-to-run noise, shown by running today's module twice: Motion/Loops (still moving), Template list: messages and System change overlay (they differ between two runs of the same module), Quick launcher dark (the caret's fade step).
  - No other picture moved: none of the 88 component entries, the Tasks app or the examples.
- 2026-12-22T09:43Z blocked: Waiting for the coordinator to push the renderer patch to the fork and name the commit to pin (after T457's fix, which may take the place before it).
- 2026-12-22T09:43Z The renderer's change is on our fork (cb0f6aa1, tag pin-2026-12-22i; read by the coordinator: 26 files, the pill's end decoded in every copy of the corner's distance, nothing changed for an element that does not ask for it).
  - The agent's proof: 1,132 pictures at both scales, light and dark, patched against today's: 1,100 identical byte for byte; 24 differ and are this change's own; 8 differ between two runs of today's module too.
  - Start time on the Mac, six starts each, alternated: warm 847 ms on main, 856 ms patched.
  - The liquid scene's pill takes the same end from the same named value, so the overlay does not jump where the scene hands over to the element at rest.
  - It lands after the fonts fix and the macOS scrolling fix, which take the fork's earlier places.
- 2026-12-22T09:44Z unblocked
- 2026-12-22T09:44Z For the weekly performance review (coordinator's ask): a cold start of the canvas on macOS takes 4 to 8 s, on main's module (de03c1af) as on this branch's.
  - How measured: a one-entry canvas snapshot (kit-canvas snapshot apps/canvas/entries --only "Pill ends" --scale 2, the Mac build's environment), timed from the command's start to its end, with HOME set to a fresh folder before each start so the renderer has no pipeline cache. Six starts per module, alternated with the other module.
  - Cold: median 6.8 s main, 5.0 s this branch (one main start took 35 s). Warm (the same HOME again): median 847 ms main, 856 ms this branch.
  - Likely cause: the built-in shaders are compiled from WGSL at run time, since the sentinels and Metal libraries went stale with the continuous corners at the port.
- 2026-12-22T09:45Z Pin moved on the branch to the fork's cb0f6aa1 (tag pin-2026-12-22i), which carries the pill's end as pushed by the coordinator; its change is the same as the exported patch, line for line.
  - kit/patches/rune/pill-ends.patch is now the fork's commit; the README note says what a move must carry.
  - Commit e94a1a08, local. Building the native module from the pin on the Mac.
- 2026-12-22T09:50Z From the pin on the Mac: pill-ends.mjs 18 of 18 PASS at scale 1 and at scale 2 (the pills light and dark, and the hand-over). Branch pushed (head e94a1a08) for an early verdict; not the landing run.
- 2026-12-22T09:52Z Owner's pause (relayed by the kit coordinator, 09:51Z): nothing of mine runs on the Mac; the only job left is the branch's run on GitHub Actions (51026641174), read every few minutes.
- 2026-12-22T10:39Z Early run 51026641174 on e94a1a08 (not the landing run): passed, every job on arm64 and x86_64.
  - Pictures, byte for byte against main's run 51008686063 (4cb50a0c, the same kit sources as the branch's base): per unit-pictures job, arm64 and x86_64 alike, 10 differ and 6 are new, all of them this change's; nothing else differs.
  - The 10 that differ are at scale 2, light and dark: now-playing every state, overlay from the black bar, its motion in stills, overlay with the now-playing motion, and its stills.
  - The 6 new are Pill ends (compare) at scale 1 and 2, plus the stills at scale 1, light and dark.
  - pill-ends.mjs in the pictures job: 36 PASS lines on each architecture, no FAIL. I looked at the x86_64 Pill ends at 2x, dark: correct.
  - Nothing run on the Mac for this (the owner's pause holds).
- 2026-12-22T10:39Z blocked: Waiting on the kit coordinator's word to merge main (after T457 moves main's pin to h) and push the landing run with [x86_64].
- 2026-12-22T10:40Z The early run on the fork's pin with the patch (51026641174 on e94a1a08) passed every job on both architectures, as reported: 10 pictures differ and 6 are new, all this change's; nothing else differs; 36 lines of the pill-ends check pass on each.
  - Order changed by the coordinator: this no longer waits for the macOS scrolling fix. The fork commits it carries along (a selection setting, the macOS glide) do nothing until the framework sets them, and that run was green with them. It merges the command system's head and runs once more; that is the landing run.
- 2026-12-22T10:40Z unblocked
- 2026-12-22T10:42Z Merged origin/kit/t094-choices (23f13ca4) on the coordinator's word: T347 now lands before T457 and moves main's pin from e to i. Conflicts in Cargo.toml/lock (kept i), changes.md (every entry kept), the renderer patches' README (both notes kept; the pin line lists e, f, g, h, i). Pushed cd6f209e with [x86_64]: the landing run.
- 2026-12-22T11:16Z Landing run 51036927004 on cd6f209e: passed, all 19 jobs green on arm64 and x86_64, the macOS job included.
  - pill-ends.mjs: 36 PASS on each architecture, no FAIL.
  - Pictures, byte for byte against run 51031503346 (23f13ca4, the head beneath, whose kit tree main holds): on each architecture 10 differ and 6 are new, the same 16 as the early run and all of them this change's; nothing else differs, nothing is gone.
  - image-fonts 13 PASS + 1 REPORT (shard 2), back-to-back 6 PASS + 3 KNOWN (shard 3), commands 6 PASS (commands.*), on both architectures, under pin i.
  - Totals: arm64 2619 PASS, 22 KNOWN, 0 FAIL; x86_64 2494 PASS, 22 KNOWN, 9 UNJUDGED (shard 2's compositor parts, by design), 0 FAIL.
  - macOS job: the native module built from pin i (3m31s); its 6 warnings are in busy, drags and shape code that this change does not touch.
- 2026-12-22T11:16Z Correction to the last entry: the macOS job's 6 warnings are in backend-rune's lib.rs (a variant never constructed), drags.rs and shape.rs, none of them touched by this change (not 'busy').
- 2026-12-22T11:17Z checked: After the owner's word: the style value's name agreed with the coordinator, checks (pictures at both scales, the resolver and conformance lines), the fork commit with its note and proving check, the workflow run, landed; the overlay and now-playing pills use it
- 2026-12-22T11:17Z done
- 2026-12-22T11:18Z Cleanup after landing: removed build/t347 (2.9 GB: snapshots, both runs' pictures and logs, start-time and zero-difference scratch) and my three fork clones under the worktree's build/ (rune 687 MB, rune2 482 MB, rune2-base 325 MB; rune2's uncommitted change was the one now in the fork as cb0f6aa1). Nothing of mine on the remote machine: T347 never used it. Left: the native module build-mac made for this worktree, build/kit-mac/target/addon-agent-ae517d9b5c0914966 in the main checkout (32 MB), which I do not delete from the main checkout; the worktree itself.

## Result

The pill's longer, smoother end is on main as 08bfee93, at the owner's value (0.25) on the bar's black pills and the overlay's pill; every other shape is as it was.

Read by the coordinator in the landing run (19 jobs green on both architectures, macOS's build included): the 44 pill lines on each, and the fonts, click and command checks passing beside it under the new renderer pin. By the agent's byte-for-byte comparison, 10 pictures differ and 6 are new on each architecture, all of them this change's.

The renderer's change is a commit on our fork, and main's pin moved to it.

Not verified: nobody has looked at the pills on a real screen since the design round; the owner's canvas shows them after its next rebuild.
