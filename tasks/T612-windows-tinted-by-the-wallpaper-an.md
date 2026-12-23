---
id: T612
title: Windows tinted by the wallpaper: an exploration for the material
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T04:01Z
---

## Goal

The owner, 2026-12-22, to the coordinator:

"have an agent explore the same \"tint windows with wallpaper\" option that macOS has. That would help make our window background material look less grey all the time"

An exploration, designed with the owner in the canvas before anything is verified (a design round):

- what macOS's option does, from its public documentation and from what can be seen from outside: where the tint's color comes from, which surfaces take it, how strong it is in light and in dark, what happens when a window moves or the wallpaper changes;
- candidates for our material (D226), in the desktop example of the canvas, over several wallpapers, light and dark: no tint (today), a tint from the wallpaper's overall color, a tint from the wallpaper under the window, each at a few strengths, on the window's chrome only and on chrome and content;
- with the blur behind windows on (T530) and off, since a tint must also work where the blur is not offered;
- what each candidate asks of the compositor and of the framework, and its cost per frame, said and not yet built.

Clean room: public documentation and behavior observed from outside only; no code, table or asset of another system.

## Done when

- [ ] A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- [ ] Compare entries in the canvas: the candidates over several wallpapers, light and dark, with a strength control, looked at by the coordinator
- [ ] The owner says which candidate and strength are right, in the task's thread
- [ ] What the chosen one asks of the compositor and the framework, as tasks; nothing built before

## Log

- 2026-12-23T04:01Z Branch kit/t612-wallpaper-tint from origin/main (2aa9cba5b), in its own worktree under build/; npm ci done. Next: public research on the macOS option.
