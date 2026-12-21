---
id: T313
title: Desktop: a centered now-playing indicator in the black bar (prototype)
status: in-progress
owner: now-playing prototype agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:40Z
preview: canvas kit/t313-now-playing: Desktop: now playing in the black bar (compare); Desktop: now playing in the black bar, every state (compare); Desktop: now playing in the black bar, a 1280 pt screen (compare)
---

## Goal

The owner, 2026-12-21:

"Idea to prototype: with the black menu/status bar, let's imagine what a centered 'now playing' indicator could look like."

"(Taking inspiration from the overlays too)."

A prototype in the canvas, as a design round (kit/docs/design-rounds.md): candidates for an indicator in the middle of the black bar that shows what is playing, in the manner of the overlay that comes out of the black bar (T226). The owner looks in the focused canvas from this task and answers in its thread; nothing is checked or landed before the owner says which direction is right.

## Thread

- 2026-12-21T09:30Z agent, iteration 1: Three rough candidates for a now-playing indicator in the middle of the black bar, live on the desktop, then every state side by side, then on a 1280 pt screen.
  - A. In the bar: an item like a menu title, with the artwork, the title, the artist and a tiny live level; a press drops a black panel joined to the bar.
  - B. A tab from the bar: the bar's black comes down 12 pt in the middle with the artwork, the title and a progress line; it narrows when paused, goes back into the bar when nothing plays, and grows into the panel when pressed.
  - C. A line on the edge: the title alone in the bar and the position as a thin line along the bar's lower edge; a press drops a pill apart from the bar, like the volume overlay.
  - Try them with the Candidate switch, Previous, Next and Play or Pause, and press the indicator.
  - Waiting for: which direction, and what to change.
- 2026-12-21T09:32Z owner: The "in the bar" option is not bad. We need to blurfade when the text changes, and flip the album art like Apple does, and we need to fade-truncate the end of the title/band name if too long.
- 2026-12-21T09:32Z agent, state: seen
- 2026-12-21T09:34Z agent, iteration 2: A track change now flips the artwork over and blur-fades the text; a long title or artist fades out at its end.
  - Flip: the old artwork turns away to its edge (160 ms) and the new one turns in from the other edge (160 ms), drawn with perspective.
  - Text: the new title and artist blur-fade in where the old ones blur-fade out (0.3 s), with no travel.
  - Long text: the title or the artist fades out over its last 16 pt instead of an ellipsis. The title takes up to 62% of the width, the artist the rest.
  - To see it: press Next in the first entry; Long title shows the fade. The second entry holds a moment of the flip. All three candidates share this, A included.
  - Waiting for: what to change next, or which direction.
- 2026-12-21T09:39Z owner: Ok, multiple things:
  - 1. For the spec: the flip should only be when the art changes.
  - 2. The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.
  - 3. The option I like is A, and we can go with this for now, but we'll need a special case for macbooks with notches. Can you prototype that case? Maybe more a dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the right, and when the song changes it expands for just a little bit under the notch so that we can see the title or something?
  - We'll need the visualizer to be real, not just a stack animation.
- 2026-12-21T09:39Z agent, state: seen
- 2026-12-21T09:39Z agent, state: working on it: the flip only when the artwork changes, then the notch case (a new entry)

## Done when

- [ ] Two or three candidates in one canvas entry, at rest and in use (a track playing, paused, changing track, nothing playing), in the desktop with the black bar
- [ ] The first iteration in the owner's inbox with the focused canvas
- [ ] The owner's remarks answered in the thread; the chosen direction and its values in the log
- [ ] Only then: checks, a run, landing

## Log

- 2026-12-21T09:20Z Placed under the plan's row for the desktop's pieces chosen from candidates in the canvas (a prototype only; nothing is built into the shell from it before the owner chooses). Given to the agent that built the overlay's pill, as a design round.
- 2026-12-21T09:20Z started
- 2026-12-21T09:30Z preview: canvas kit/t313-now-playing: Desktop: now playing in the black bar (compare); Desktop: now playing in the black bar, every state (compare); Desktop: now playing in the black bar, a 1280 pt screen (compare)
- 2026-12-21T09:30Z Iteration 1 posted (local commit 82ffddef on kit/t313-now-playing, not pushed):
  - three entries: the live desktop with a candidate switch, every state side by side, a 1280 pt screen
  - candidates: A in the bar, B a tab from the bar, C a line on the edge, each with its panel
- 2026-12-21T09:34Z The owner, 2026-12-21T09:32Z, in the thread:
  - "The \"in the bar\" option is not bad. We need to blurfade when the text changes, and flip the album art like Apple does, and we need to fade-truncate the end of the title/band name if too long."
  - Done in local commit 4fdef94c (iteration 2):
  - the artwork flips over on its vertical axis: 160 ms out, 160 ms in, with perspective
  - the text blur-fades in place (0.3 s)
  - a long title or artist fades out over its last 16 pt
  - the fade is a stand-in: an end-only, sideways scroller fade, since the framework has no fade for truncated text (listed in kit/design/gaps.md)
- 2026-12-21T09:39Z The owner, 2026-12-21T09:39Z, in the thread:
  - "Ok, multiple things:
  - 1. For the spec: the flip should only be when the art changes.
  - 2. The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.
  - 3. The option I like is A, and we can go with this for now, but we'll need a special case for macbooks with notches. Can you prototype that case? Maybe more a dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the right, and when the song changes it expands for just a little bit under the notch so that we can see the title or something?
  - We'll need the visualizer to be real, not just a stack animation."
  - Settled: A (in the bar) is the direction for now. The artwork flips only when the artwork changes. Point 2, a standard blur cross-fade control, is framework work and was passed to the coordinator. Next: the notch case, as a new entry.
- 2026-12-21T09:40Z Owner, 2026-12-21T09:39Z, in the thread: chose A ('in the bar') for now. Two points outside the prototype, passed to the coordinator:
  - 'The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.' Becomes a framework task of its own (T318).
  - 'We'll need the visualizer to be real, not just a stack animation.' In the shell that needs the audio output's levels from the system (only levels reach the shell, never the audio), and what is playing and its controls from the players: a service piece, told to the base system's coordinator as a coming need. The prototype uses a made-up signal meanwhile and says so.
