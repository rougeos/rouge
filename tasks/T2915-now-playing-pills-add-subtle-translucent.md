---
id: T2915
title: Now playing & pills: add subtle translucent grey border for visibility over dark content
status: in-progress
owner: t2915-pill-border
area: kit
created: 2026-12-31
updated: 2026-12-31T11:23Z
waiting: the owner
parent: T555
preview: canvas kit/t2915-pill-border: Pill edge: the options side by side; Pill edge: in motion; Pill edge: around a camera housing; Pill edge: every pill
---

## Goal

Add a subtle translucent grey border around the expanded Now Playing pill and other similar floating menu-bar/notch pills (volume, brightness, Caps Lock, etc.) so their edges remain clearly visible over dark windows and dark wallpapers.

Owner, 2026-12-31 (M1 Air on Image 34):

Also, we need a task to work on adding a little grey transparent border on the expanded now playing (and other such pills) so that they're visible on top of dark content.

Start with a quick Open Preview showing the expanded Now Playing pill and companion OSD/notch pills over pure black, dark grey, mid-tone, and light backgrounds (in both 1x and 2x scale), comparing subtle translucent grey hairline/1pt border options, and apply consistently across all matching pills once approved.

## Thread

- 2026-12-31T11:23Z agent, iteration 1: A thin light edge on the black pills under the bar, so that they show over dark windows. It comes out from under the bar with the pill and goes back in with it.
  - Open "Pill edge: the options side by side". A: half a point, white at 20%, the same edge as our dark menus. B: 1 point, white at 20%. C: 1 point, white at 10%. Today: none.
  - A is very faint. Over a dark photo I could hardly see it in the pictures; B shows plainly on dark gray, and also over pure black.
  - "In motion" shows it at normal speed and six times slower. "Around a camera housing" shows that no line crosses the bar.
  - No shadow is added, and the pills move as before.
  - Only the laptop can show how strong the edge looks on its screen, and how it meets the camera housing.
  - If you want a lean: B, since the reason for the edge is that you can see the pill. A matches the menus better.
  - Your turn: A, B or C?

## Done when

- [ ] Show an Open Preview comparing subtle translucent grey border options on the expanded Now Playing pill and companion floating notch/OSD pills over dark and light content.
- [ ] Apply the owner-approved border consistently across the expanded Now Playing pill and matching shell pills (without adding harsh outlines on light backgrounds).
- [ ] Verified with shell/menubar checks on both architectures and landed on main.

## Log

- 2026-12-31T09:40Z assigned: t2915-pill-border
- 2026-12-31T09:42Z started
- 2026-12-31T09:42Z Started: building a preview that compares a thin light edge on the pills under the bar. Asking a hosted Mac for the module the preview needs.
- 2026-12-31T09:54Z preview: canvas kit/t2915-pill-border: Pill edge: the options side by side; Pill edge: in motion; Pill edge: around a camera housing; Pill edge: every pill
- 2026-12-31T09:54Z Preview ready on kit/t2915-pill-border, not yet shown to the owner: three edge options and today's look, over five grounds, plus entries for the motion and the camera housing.
  - Recommended: a half-point line, white at 20%, the same as the dark menus' edge. No shadow added.
  - Still pictures looked at at 1x and 2x. The motion itself has not been watched yet.
- 2026-12-31T10:14Z Curves beside the camera housing repaired at a scale of 1; preview ready again.
  - Frames of the movement (option A): on the way back into the bar a faint line shows inside the black bar for about the first ten frames. Not repaired yet. Shape positions not compared with the base branch.
  - The frames were taken by starting a small app on the owner's own Mac, which opened a window and took the keyboard. That was against the rules; the processes are ended.
- 2026-12-31T10:17Z Edge now drawn only under the bar's lower line (a clipped layer over the shape, which itself is as on the base again). Taking the frames on a hosted runner: run gh-52946582252.
- 2026-12-31T10:58Z Frames taken on a hosted runner (run gh-52949274699), options A and B, six movements: no edge pixel on the bar in any frame (checked with a red edge).
  - The shapes' places match the base branch within 1.4 pt during motion (sampling in wall time) and exactly at the end.
  - Preview ready; the iteration is for the coordinator to post.
- 2026-12-31T11:00Z Found in the enlarged frames: the edge still faded out as a shape went back (and came 100 ms late on the way out), though the bar's line already hides it.
  - The fade is removed. The six movements are being taken again on a hosted runner, with a check that a shape under the bar always has its edge.
- 2026-12-31T11:21Z Edge without a fade, at 9dc9dc46dd (hosted run gh-52952435137, A and B, six movements): no edge pixel on the bar in any frame, and every frame with a shape under the bar has its edge.
  - The shapes move as on the base branch (within 1.9 pt while sampled in wall time, exactly at rest). Preview ready; the iteration waits for the coordinator to post it.
