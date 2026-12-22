---
id: T329
title: Compositor: windows on the image have no shadow (the painter's piece is refused, and the fallback draws nothing)
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T23:13Z
---

## Goal

Seen in the first pictures of the play set on the image (2026-12-21): no window has a shadow. The compositor's log has one 'could not paint' line: it refused the painter's shadow piece, whose reach (104, the design's shadow token for a window) is over the compositor's own limit for a shadow's reach (48).

Two faults: the limit and the design disagree, and nothing caught it before an image did (the painter's check runs against the compositor in the workflow and passed); and on a refusal the compositor is meant to draw its own plain shadow, and the picture shows none.

Windows on the image have the design's shadow, and a refused piece still leaves a shadow.

## Done when

- [x] The cause of each fault stated: why the limit is 48 and what the design's shadows need at scale 1 and 2, active and inactive; why the fallback drew nothing
- [x] The fix, with the memory a shadow piece costs at the new limit stated
- [x] A check that fails on today's main: the real painter's pieces for the real design tokens are accepted by the compositor's real limits (not a stand-in's), and a refused piece leaves the fallback shadow
- [x] Seen in a picture from the image

## Log

- 2026-12-21T10:34Z started
- 2026-12-21T10:46Z Causes found.
  - The limit: the compositor asks each window's shadow piece with room for a reach of 48 points (frames.rs, SHADOW_REACH_MAX, set in T120 before the design's tokens were sized against macOS's in T155). The design's active window shadow in light is 0 24px 80px, a reach of 104 points; kit's painter refuses a reach larger than the picture's corner (58 points at our radius 10), so the piece was answered failed (badNumbers) and the compositor logged 'could not paint'. Dark reaches 59, inactive 22 (light) and 24 (dark): only the active light one was over.
  - The fallback: there was none for a shadow. By design since T120 the fallback was square corners and no shadow (frames.rs header, README), so a refused shadow left nothing; nothing was broken in the fallback, it did not exist.
  - Why no check caught it: kit's painter check asked the shadow at a size copied by hand from the compositor (48 in painter.py's app_shadow) and expected the refusal ('refused on our side until the compositor's reach is raised'); the compositor's own suite uses a test painter reaching 24. Neither asked the real painter at the real compositor's own size.
- 2026-12-21T10:46Z Checks first, seen failing on main (compositor suite, new step shadow_reach, pixman, 6 of 6 failed): at 1x and 2x, the design's reach of 104 accepted and drawn all the way; a refused shadow still leaves one; no painter still leaves one.
  - kit's painter check (painter.py): shadows-accepted asks the real painter for every window shadow (light and dark, active and inactive, radius 10 and 18) through a new control command, test_shadow, which asks exactly as a frame does (frames::shadow_key), so no size is copied into the check. On main that command does not exist and the check fails; the real refusal on main is the badNumbers line its old check expected.
- 2026-12-21T10:46Z The fix (local, passing on pixman; full suites running).
  - SHADOW_REACH_MAX 48 to 104, the design's largest (said where it is defined).
  - The shadow piece's bound from it: 545 pixels a side, the largest radius (32) at scale 2. A larger radius at a larger scale has no piece and gets the shadow made in code.
  - Memory, one shadow piece: radius 10 at 1x 205 KiB (was 53), at 2x 816 KiB (was 212); radius 18 at 2x 934 KiB; the bound 1160 KiB. Each framed window keeps its own slices of it, about as large (the real painter's corner is the whole picture): about 0.8 MiB a window at 2x, was 0.2.
  - The store's worst case: 117 MiB (was 104): two sets of 48 pieces at the shadow's bound, and a spinner sheet each. A desktop uses a few MiB.
  - The shadow made in code: 16 points deep, black at 28% at the edge active (14% inactive), fading out; drawn whenever there is no piece (none yet, no painter, refused).
- 2026-12-21T10:53Z From the framework agent, a correction: no shadow and square corners IS the compositor's documented fallback for a refused piece (the header of frames.rs), so the fallback is not broken. The one fault is the refusal: the compositor asks for a corner of 48 + radius = 58 pt (its limit for a shadow's reach is 48) and the painter answers with the design tokens' reach, 104 pt.
- 2026-12-21T10:59Z Pushed kit/t329-shadows: checks f4b1f435, change 33259ee2 (signed). Locally: clippy clean, 12 unit tests, the full suite on pixman and on GLES with 0 failed. Waiting on runs: desktop 50785640619, kit 50785640669 (with the painter's job).
- 2026-12-21T11:07Z Changed course on the piece's bound: kept at 512 pixels a side (ba8dd278, not pushed yet: waiting for the runs in progress to end). 545 would have disagreed with the protocol (rouge-painter-v1.xml says 512) and with kit's painter, which refuses a shadow over 512 itself.
  - The design's reach at scale 2 fits a radius up to 23 points: 457 pixels at our frame's 10, 489 at a kit app's 18.
  - A larger radius at scale 2, or a larger scale, gets the shadow made in code.
  - So the store's worst case stays 104 MiB. A piece at radius 10: 205 KiB at 1x, 816 KiB at 2x (was 53 and 212).
  - Locally after it: clippy, unit tests, and the shadow, frames, painter and pieces steps on pixman and GLES, 0 failed.
- 2026-12-21T11:29Z Runs on 33259ee2 green: desktop 50785640619 success; kit 50785640669 success, with the painter's job against our compositor. painter.app.scale-1 and scale-2 shadows-accepted PASS: every window shadow (light and dark, active and inactive, radius 10 and 18) painted, none refused (sides 229 and 245 at 1x, 457 and 489 at 2x).
  - Pushed ba8dd278 (the bound kept at 512; touches only the compositor, so no kit run): desktop run 50790662174 going.
- 2026-12-21T11:53Z Desktop run 50790662174 on ba8dd278: success. Branch kit/t329-shadows is ready to land (head ba8dd278).
  - Not done here: seen in a picture from the image (needs an image built with it). kit/docs/painter.md, 'Shadow reach', still says the compositor takes 48 and draws its own shadow in its place: outside what I may change; it wants the new numbers (104, 512, the shadow made in code).
- 2026-12-21T11:54Z Landed on main (f2016807): the kit run with the painter's job (50785640669) and both desktop runs (50785640619, 50790662174) read green by the coordinator, and the compositor's code read. The last commit keeps the protocol's bound of 512 pixels (489 at scale 2 with radius 18). kit/docs/painter.md's 'Shadow reach' paragraph corrected by the coordinator (b47649cf). Left: seen in a picture from the image, with T299's push.
- 2026-12-21T23:13Z checked: The cause of each fault stated: why the limit is 48 and what the design's shadows need at scale 1 and 2, active and inactive; why the fallback drew nothing
- 2026-12-21T23:13Z checked: The fix, with the memory a shadow piece costs at the new limit stated
- 2026-12-21T23:13Z checked: A check that fails on today's main: the real painter's pieces for the real design tokens are accepted by the compositor's real limits (not a stand-in's), and a refused piece leaves the fallback shadow
- 2026-12-21T23:13Z checked: Seen in a picture from the image
- 2026-12-21T23:13Z done

## Result

Landed on main as f2016807 on 2026-12-21, and seen by the coordinator on main's own image in the VM the same day: Messages and the other windows carry their shadow, the windows behind dimmed.
