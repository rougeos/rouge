---
id: T315
title: Framework: an edge fade on any element, and a fade for cut-off text
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-21
updated: 2026-12-27T23:20Z
---

## Goal

Two design rounds on 2026-12-21 needed the same thing the framework does not have, and each stood in for it with something that shows:

- Notifications (T203), the owner: "The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left." Stood in for by a ramp in the box's color, which shows as a lighter patch on a banner's see-through material.
- Now playing (T313), the owner: "we need to fade-truncate the end of the title/band name if too long." Stood in for by a sideways scroller, which lets a cut-off title be scrolled.

So: an alpha fade at an element's edge, without a scroller (which edge, its length, an inset before the edge, and a band across the other axis so that only part of the edge fades), and for a text that is cut off, a fade at its end in place of the ellipsis.

It is an alpha fade of the content, as the scroll fade is, so it is right over a translucent material.

## Done when

- [x] A short proposal of the classes and props, read by the coordinator before the build (names without anything of the renderer)
- [x] The edge fade on any element and the fade for a cut-off text, in core, the style system and the backend; the renderer's part as a patch file for the coordinator to push to the fork
- [x] Checks: pictures over an opaque and a translucent ground, right-to-left, a text that fits (no fade) and one that does not; cost stated
- [ ] The two rounds' stand-ins replaced once it is on main

## Log

- 2026-12-21T09:38Z started
- 2026-12-21T09:38Z Proposal (framework agent), for the coordinator's reading before the build. Branch kit/t315-edge-fade from main.
  - What the renderer has today, read in the fork at the pin (3c837460):
  - The scroll fade is not the only soft alpha clip. Any element can carry a soft clip with a fade width per side (clip_fade, and a linear twin). It is applied per drawn piece (each glyph run, each box) by the same clip maths as the scroll fade, with no offscreen layer, so it is right over a translucent material and costs about what a plain clip does. The notifications agent's reading (scrollers only) is not right.
  - It lacks two things the edge fade needs: an inset before the edge (clear between), and a band so that only part of an edge fades.
  - Cut-off text: the renderer has a one-line fade truncation. It fades only when the text overflows, at the end of the paragraph's own direction (the start for right-to-left), 1.5 em by default, again per glyph. It has no fade for a clamped multi-line text: a line clamp turns it off.
  - (a) The edge fade on any element. Classes, logical so right-to-left mirrors:
  - edge-fade-s-N, edge-fade-e-N, edge-fade-t-N, edge-fade-b-N: the fade's length at that edge (spacing values or [24px]); edge-fade-N for all four.
  - edge-fade-inset-e-N (and -s, -t, -b): how far before the edge the fade ends, clear between (the controls' room).
  - edge-fade-band-e-b-N: on that edge, only a band N long fades, measured from the cross axis's bottom (-t- from its top; for the t and b edges, -s- and -e-). The notification case: edge-fade-e-6 edge-fade-inset-e-[60px] edge-fade-band-e-b-5.
  - edge-fade-none.
  - Inline: edge_fade_s/e/t/b, edge_fade_inset_s/e/t/b, edge_fade_band_s/e/t/b with edge_fade_band_from_* (start or end), beside the scroll fade's fade_* fields.
  - The curve is the scroll fade's ease-in-out (the soft clip's eased ramp).
  - (b) A cut-off text that fades at its end in place of the ellipsis:
  - truncate-fade: one line, fades only when cut off, at the end of the text's own direction (the start for right-to-left), 1.5 em; truncate-fade-N for its length.
  - With line-clamp-N, only the last visible line fades, and only when lines were cut.
  - Inline: truncate: "fade" beside true and false, and truncate_fade for the length. It works with lines (line-clamp).
  - What the fork needs, one patch file under kit/patches/rune/proposed/ for you to read:
  - 1. An inset per side for the soft clip: the clip's rectangle drawn in from the element's box by that much on that side.
  - 2. A band per side: the side's fade and inset apply only to pieces drawn within the band, judged by each piece's rectangle on the other axis. That decision is made when the pieces are built (once per layout), not in the shader. It is exact for text lines and rows, the cases at hand. A single drawn box straddling the band's edge is faded whole or not at all, which I will state in the docs.
  - 3. The fade truncation on the last visible line of a clamped text, the line clamp keeping its cut with no ellipsis.
  - No shader changes, so the software painter needs no change of its own; the cost check will say whether that holds.
  - Open choices: none, unless you prefer the band named another way. I go on with this in ten minutes without an answer.
- 2026-12-21T09:47Z Stage 1 (one-line fade truncation) split onto its own branch, as the coordinator asked: kit/t315-truncate-fade.
  - Needs no fork change: the renderer's own one-line fade truncation, reached through the style system.
  - Core: truncate is now a mode (true, false or "fade") and truncate_fade its length in points; the style resolvers, utilities.css, the backend, the README, a test app, a check (truncate-fade part) and a bench.
  - Work in progress at 25d932e2; checks on the remote machine next.
- 2026-12-21T09:54Z Stage 1 checked on the remote machine (head a later commit on kit/t315-truncate-fade): the new behaviour part truncate-fade passes, 26 checks.
  - The fade's alpha, read column by column against the same title clipped hard, follows the eased ramp over 21 pt (1.5 times 14 pt) within 0.006, and over 32 pt with truncate-fade-8; the same over the opaque ground and the translucent pane, light and dark.
  - Its last device pixel shows the ground exactly; a title that fits is the same picture as without the class; a Hebrew title fades at its left and keeps its right.
  - The whole string is the accessible name, faded, cut or not. There is no overflow tooltip in the framework today, for truncate or for this, so there is nothing more to keep.
  - Style conformance: 715 class lines equal in the two resolvers.
  - Cost (tests/bench/truncate_fade.py, 400 cut titles scrolled, CPU painter, 12 rounds):
  - scale 1: 3.41 ms of CPU a frame with the fade against 3.77 with the ellipsis; the paint thread 0.58 against 0.29.
  - scale 2: 4.55 against 4.89; the paint thread 1.03 against 0.95.
  - No GPU on the remote machine: not measured there.
- 2026-12-21T10:38Z Stage 1 (truncate-fade, one line) is green: kit/t315-truncate-fade at 60a3a7fd, workflow run 50774614603.
  - arm64: build, unit-pictures, conformance, behaviour-1 and behaviour-2 passed; macOS compile passed.
  - The fade does not hide the cut text: the accessible name stays the whole string (tf.a11y.*). The framework has no overflow tooltip today, so there is none to keep.
- 2026-12-21T10:38Z Stage 2 on kit/t315-edge-fade, against the proposed renderer patch (applied on the remote machine through a cargo patch): the truncate-fade and edge-fade parts pass, 50 checks.
  - The band first culled text past the inset as it was drawn, so lines outside the band were cut. Fixed by giving the subtree the box's clip on a banded side and putting the inset fade only on pieces in the band when the walk leaves it.
  - A fading clamp no longer gets the ellipsis (the clamp's elision is skipped), a clamp that fits is the same picture as the plain clamp, and a Hebrew clamp fades its last line at the left (the line's end is taken from its drawn pieces).
  - The checks read the bars' cover (alpha) per column, so they hold on the translucent ground too.
- 2026-12-21T10:39Z Stage 1 landed on main, 22a51094 (branch head 60a3a7fd; run 50774614603 green, 8 of 8 with the macOS compile; the coordinator read the Rust side; the two behaviour lists merged with the cross-fade's part, partition check passing): truncate-fade and truncate-fade-N for a one-line text. Main's run on the merge is the one to read. Stage 2 (the edge fade on any element, the fading clamp, the fork patch) is in work.
- 2026-12-21T10:52Z Edge fade cost (tests/bench/edge_fade.py, CPU painter, 400 one-line texts with the notification's fade against the same clipped plainly, glided 12 rounds; remote machine, no GPU): within noise.
  - scale 1: fade 1.55 ms of CPU a frame (paint thread 0.14) against plain 1.39 (0.12).
  - scale 2: fade 3.67 (paint thread 0.63) against plain 3.96 (0.76).
  - main merged into kit/t315-edge-fade (cross-fade's part kept in shard 2 beside truncate-fade and edge-fade). Patch ready for the coordinator to push to the fork.
- 2026-12-21T10:53Z Stage 2's fork patch read by the coordinator (drawing code only, 21 files, +427 -8) and pushed to the fork: c1e61dbb on patched, tag pin-2026-12-21f. The agent moves the pin and runs the workflow. It adds a 44th patch to port in the rebase (T042), in the paint files upstream moved.
- 2026-12-21T10:57Z The patch is on the fork (c1e61dbb, tag pin-2026-12-21f); the pin moved on kit/t315-edge-fade at f1ce8fbd (12 lines of kit/Cargo.toml and the lock; cargo update -p rune changes nothing more, the lock checks with --locked). proposed/edge-fade.patch is gone and its note is in the pin.
  - At the new pin on the remote: truncate-fade and edge-fade parts, 50 checks passed.
  - Workflow run 50785296032 started.
- 2026-12-21T11:46Z Stage 2 at the new pin: kit/t315-edge-fade at f7858393, workflow run 50788716690.
  - arm64: build, unit-pictures, conformance, behaviour-1 and behaviour-2 (with truncate-fade and edge-fade) passed; macOS compile passed; x86_64 build, unit-pictures, conformance and behaviour-1 passed, behaviour-2 still running when reported.
  - The first run (50785296032) failed one picture check: the canvas entry's faded bar was wider than the stage. The bar now fills its box (f7858393).
- 2026-12-21T11:47Z Main merged in (its pin had moved to d4eb1a3f) and the renderer's pin set to fa381538 (tag pin-2026-12-21i), the fork's head: it holds c1e61dbb, the scroll commits and one motion commit. - kit/t315-edge-fade at 07fd841d, workflow run 50793711892. - Both patch notes kept in kit/patches/rune/README.md, each saying kit pins fa381538.
- 2026-12-21T12:24Z Run 50793711892 on 07fd841d (main merged, pin fa381538) passed: every job on arm64 and x86_64, and the macOS compile.
- 2026-12-21T12:25Z Stage 2 landed on main (921f6af2), run 50793711892 green on arm64, x86_64 and the macOS compile, read by the coordinator with the framework code: edge-fade-* for any element (a length, an inset and a band per side) and a clamped text fading its last line; the renderer's pin is fa381538.
- 2026-12-21T12:25Z checked: A short proposal of the classes and props, read by the coordinator before the build (names without anything of the renderer)
- 2026-12-21T12:25Z checked: The edge fade on any element and the fade for a cut-off text, in core, the style system and the backend; the renderer's part as a patch file for the coordinator to push to the fork
- 2026-12-21T12:25Z checked: Checks: pictures over an opaque and a translucent ground, right-to-left, a text that fits (no fade) and one that does not; cost stated
- 2026-12-21T12:25Z On main as 921f6af2. What remains is Done-when 4, the two rounds' stand-ins. - The notifications agent (T203) and the now-playing agent (T313) were told that the edge fade and the clamped fade are on main. Each drops its stand-in when it next merges main; the now-playing branch only if it uses one, without restarting its run. - Renderer nits for a later fork commit: the unused r_exact in clamp_fade_line, and close_clip_bands walking the ancestors once per open band (both in the patch note's Later).
- 2026-12-21T13:03Z The framework agent's part is complete (items 1 to 3). Left: the two design rounds drop their stand-ins (the notifications round did in its iteration 3, local; the now-playing branch if it has one), closed when those land.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. Only its last item is open (a stand-in for the now-playing pill), which waits for that pill's design round
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: the real item is in the menu bar. The prototype's stand-in is replaced by it or taken out.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
