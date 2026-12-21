---
id: T303
title: Compositor: the lesser findings left from the fullscreen readings
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T08:29Z
---

## Goal

What the outside readings of the compositor's fullscreen work (T263) found and that was not fixed before it landed, none of them a way to keep the person in a window:

- a window may ask to be maximized while it is flagged or in the quiet time after a take-out (it stays under the top layer, as ruled);
- state kept on a surface can outlive its toplevel (the way-out flag, an owed configure, a resize in progress);
- the pointer's focus is not refreshed after a popup is destroyed, after a top or left resize's commit, and at the end of a move;
- a button release reaches a client when the chord's press had no window under it;
- unmaximize by dragging the bar;
- eight lesser findings of the first reader, numbered 10 to 14, 16, 18 and 19 in T263's log.

Each gets its check first, seen to fail, then the fix. Placed after the first image to play with (T299).

## Done when

- [ ] Each item fixed with its check, or ruled not a fault with the reason
- [ ] Landed on main on a run the coordinator has read

## Log

- 2026-12-21T08:03Z From the base system's coordinator, 2026-12-21: our compositor does not remove its own control socket when it dies (wayland-N.control stayed after the last death of the start limit); the session's stop hook removes it now. To do here: remove it at exit where we can, and take over a stale one at start.
- 2026-12-21T08:29Z started: Started on kit/t303-lesser, branched from main at b260992b. Step one: list every item with its code location, then write the checks first.
