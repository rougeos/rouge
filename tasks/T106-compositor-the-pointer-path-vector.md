---
id: T106
title: Compositor: the pointer path (vector cursors, animated by the renderer, standard cursors recognised)
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-18
updated: 2026-12-21T23:14Z
parent: T101
---

## Goal

D83 (owner, 2026-12-17): the compositor
- draws each cursor kind from its vector drawing at the display's scale,
- animates the busy cursors with the renderer at the display's rate,
- takes a kind by name from programs that use the cursor-shape protocol,
- recognises a standard cursor sent as pixels by programs that do not (how: Q98) and draws the vector one in its place,
- shows a program's own picture only when it is not a standard cursor,
- and always lets a program hide the pointer.

For when the shell's compositor is built (D66); not started. Before it: measure which toolkits rescale a theme's cursor bitmaps, which settles Q98.

## Done when

- [ ] A measurement of what X11 programs and the common toolkits send for a themed cursor (exact pixels or rescaled), with Q98 put to the owner.
- [ ] The compositor draws the standard kinds from the vector set at scale 1, 1.5 and 2, the busy cursors turning at the display's rate.
- [ ] A program's bitmap of a standard cursor is replaced; a custom picture and a hidden pointer are honoured.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:17Z D84 (owner, 2026-12-17) bounds this task: whatever a program does with the pointer (hide, lock, confine), the action that returns to the desktop releases it (T107).
- 2026-12-21T23:14Z assigned: compositor agent
- 2026-12-21T23:14Z started
