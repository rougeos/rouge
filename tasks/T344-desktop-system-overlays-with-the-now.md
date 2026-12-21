---
id: T344
title: Desktop: system overlays with the now-playing motion, instead of the liquid pills (prototype)
status: in-progress
owner: now-playing agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:09Z
waiting: the owner
preview: canvas kit/t344-overlays-motion: Desktop: overlay with the now-playing motion (compare)
---

## Goal

The owner, 2026-12-21T12:01Z, when declaring the now-playing indicator's design right (T313):

"Let's also have an agent try a version of the system overlays using this same animation instead of the liquid pills."

The system overlays are what shows a change of volume, brightness and the like (T194); today's candidates come out of the black bar as a liquid pill.

To try: the same overlays growing out of the bar with the now-playing panel's motion as the owner settled it (a spring of 0.3 s with bounce 0.15, content cross-fading with 50% overlap, the content inside the shape at all times), in the bar and around a notch.

A design round with the owner in the focused canvas: the liquid pills stay as they are beside it, to compare. Nothing is verified or landed before the owner says the design is right.

## Thread

- 2026-12-21T12:09Z agent, iteration 1: Iteration 1: the volume and brightness overlay with the now-playing motion, instead of the liquid pill.
  - The same black pill as the liquid one (232 by 44 pt, 8 pt under the bar) with the icon and the level.
  - The motion is the now-playing panel's as you settled it: a spring of 0.3 s with a bounce of 0.15.
  - The pill starts hidden inside the bar (black on black) and grows to its place.
  - Its content is inside it the whole way, and fades in with a blur from 0.1 s over 0.2 s.
  - Going back, the content fades first and the pill shrinks into the bar.
  - Two screens at once: the black bar at 1440 pt, and a 14-inch laptop at 1512 pt where the pill grows out of the notch.
  - Switches:
  - Overlay: the now-playing motion, or the liquid pill (unchanged) to compare in the same place.
  - Start in the bar: from a pill of its own width (default, like the panel starting around the item) or from a dot that widens as it comes out.
  - The spring's time and bounce.
  - Unchanged from the liquid pill: it stays 1.5 s after the last change, a change while it is out updates it in place, it is a status and never takes the focus.
  - The second entry, "... in stills", shows moments of the motion out and back, in the bar and around the notch.
  - your turn: press Volume Up and Brightness Up on both screens. Do you prefer this to the liquid pill, and which start in the bar reads better?

## Done when

- [ ] A canvas entry shows the volume and brightness overlays with the now-playing motion, beside the liquid pills, in the bar and around a notch; previewed from this task
- [ ] The owner has said which they prefer, or what to change; their words are in the log
- [ ] After the owner's word: checks, the workflow run, landed

## Log

- 2026-12-21T12:09Z started
- 2026-12-21T12:09Z preview: canvas kit/t344-overlays-motion: Desktop: overlay with the now-playing motion (compare)
- 2026-12-21T12:09Z Iteration 1 built on kit/t344-overlays-motion (f380e533, from T313's head 284def50; pushed with [skip ci]):
  - New component GrownOverlay (desktop/grownOverlay.tsx): the volume and brightness pill (the liquid pill's size, 232 by 44, 8 pt under the bar) grown with the now-playing motion.
  - The motion is shared, not copied: NowPlayingExpanded's shape, stages and fades moved into desktop/nowPlayingGrowth.tsx, used by both the now-playing panel and the overlay. The now-playing entries render identically before and after (all eight pictures and the four trees byte for byte).
  - Entries: "Desktop: overlay with the now-playing motion (compare)" (the bar at 1440 and a notch screen at 1512, change buttons, a switch to draw the liquid pill instead, start in the bar from its own width or a dot, the spring's time and bounce) and "..., in stills (compare)".
  - The liquid pill's files and entries are untouched.
  - Type check clean; both entries rendered off-screen at scale 1 and 2, light and dark, none failed.
