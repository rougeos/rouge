---
id: T347
title: Shapes: a smoother, longer end for pills (a corner's smoothing)
status: in-progress
owner: pill shape agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:24Z
---

## Goal

The owner, 2026-12-21T12:22Z, in the system overlays round (T344), after settling the motion:

"I'm not fully satisfied with the shape of the pill though, the rounded corners are still too sharp (nor enough curvature continuity), and they could be a little more elongated."

Today a fully rounded continuous corner draws each end of a pill as one curve whose run along the straight edge is at most half the pill's height; nothing in the framework sets how far the curve runs or how smooth it is.

To do: find the smallest change that lets an element's rounded end run further along its edge with continuous curvature (a longer, smoother capsule end), as a style value a developer writes and the owner can tune live; show it on the overlay pill and the now-playing pill in a design round, beside today's end.

It needs a change to the renderer, as a commit on our fork. The liquid pill's own shape is kept in step.

## Done when

- [ ] A short note: how corners are drawn today (where, with which exponents), what the established models are for a smoother, longer corner, and the smallest change proposed, with its cost
- [ ] A canvas entry shows a pill with live controls for the end's length and smoothing, beside today's end, at 1x and 2x, light and dark; previewed from this task
- [ ] The owner has chosen the values; their words are in the log
- [ ] After the owner's word: the style value's name agreed with the coordinator, checks (pictures at both scales, the resolver and conformance lines), the fork commit with its note and proving check, the workflow run, landed; the overlay and now-playing pills use it

## Log

- 2026-12-21T12:24Z started
