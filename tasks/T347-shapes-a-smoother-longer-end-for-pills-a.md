---
id: T347
title: Shapes: a smoother, longer end for pills (a corner's smoothing)
status: in-progress
owner: pill shape agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:51Z
---

## Goal

The owner, 2026-12-21T12:22Z, in the system overlays round (T344), after settling the motion:

"I'm not fully satisfied with the shape of the pill though, the rounded corners are still too sharp (nor enough curvature continuity), and they could be a little more elongated."

Today a fully rounded continuous corner draws each end of a pill as one curve whose run along the straight edge is at most half the pill's height; nothing in the framework sets how far the curve runs or how smooth it is.

To do: find the smallest change that lets an element's rounded end run further along its edge with continuous curvature (a longer, smoother capsule end), as a style value a developer writes and the owner can tune live; show it on the overlay pill and the now-playing pill in a design round, beside today's end.

It needs a change to the renderer, as a commit on our fork. The liquid pill's own shape is kept in step.

## Done when

- [x] A short note: how corners are drawn today (where, with which exponents), what the established models are for a smoother, longer corner, and the smallest change proposed, with its cost
- [ ] A canvas entry shows a pill with live controls for the end's length and smoothing, beside today's end, at 1x and 2x, light and dark; previewed from this task
- [ ] The owner has chosen the values; their words are in the log
- [ ] After the owner's word: the style value's name agreed with the coordinator, checks (pictures at both scales, the resolver and conformance lines), the fork commit with its note and proving check, the workflow run, landed; the overlay and now-playing pills use it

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
