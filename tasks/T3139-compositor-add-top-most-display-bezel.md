---
id: T3139
title: Compositor: add top-most display-bezel rounded corners (above menu bar, swipes, and cursor)
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:35Z
parent: T431
---

## Goal

Add a second, top-most level of display rounded corners in desktop/compositor/ — acting like physical rounded corners on the display itself, controlled by a setting (separate from the existing Level 1 per-desktop rounded corners under the menu bar from T431).

The owner, 2027-01-01:
"Random thing for the rounded corners:
There are two levels. The ones on a desktop, which seem to work right now.
The ones above that, above everything actually: it should be almost as if there were physically rounded corners on the display itself (that will be a setting). When enabled, they should prevent the cursor from going in the corners, and apply even while desktops are being swipes. The permanent ones at fully at the top over the menu bar even)."

Requirements:
- Level 1 (existing T431): per-desktop rounded corners under the menu bar, moving with each desktop.
- Level 2 (this task — physical-style display corners):
  - Drawn at the very top of the output above EVERYTHING: over the menu bar, over shell overlays, over full-screen windows, and stationary over the display even while desktops are being swiped.
  - When enabled, prevent the cursor from entering the rounded-out corner regions (clamp pointer coordinates to the rounded corner boundary and ensure the bezel corner mask sits above the pointer so the cursor never paints over the black corner cut-out).
  - Controlled by a setting (persisted and exposed on the compositor control socket now, ready to wire into Settings -> Screen / Appearance; default off or per-display so physically rounded screens can keep it off and square screens can turn it on — confirm default with owner when ready).

## Done when

- [ ] Compositor supports top-most physical-style display rounded corners (Level 2) drawn above everything — including the menu bar, overlays, fullscreen windows, and desktop swipe transitions — controlled by a setting
- [ ] When Level 2 display corners are enabled, the cursor is prevented from entering the rounded-out corners (clamped to the corner curve / never drawn over the blacked-out corner region)
- [ ] Existing Level 1 per-desktop rounded corners under the menu bar continue to work cleanly alongside Level 2
- [ ] Verified on both renderers (GLES and pixman) and both architectures with cursor-clamping, swipe-invariance, and above-menu-bar tests

## Log

- 2027-01-01T23:35Z Placed in Kit's plan after desktop 96, right behind T3137, which moves the code for the pointer that this changes. Two points to settle in its design: a press in the corner still reaches what is at the edge (the menu bar's first and last item), and what the setting is at first, for a screen with and without round corners of its own
- 2027-01-01T23:35Z Default settled (owner, 2027-01-01): '(For level 2: it's behind a setting, but on by default)' — Level 2 top-most display-bezel rounded corners are controlled by a setting and ON by default.
