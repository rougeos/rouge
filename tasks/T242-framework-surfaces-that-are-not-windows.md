---
id: T242
title: Framework: surfaces that are not windows (background, bars, overlays), and a window's app id
status: in-progress
owner: shell surfaces agent
area: kit
created: 2026-12-19
updated: 2026-12-19T04:45Z
---

## Goal

Brick 3 and 5 meet here. A kit app must be able to open a surface that is not a window: the desktop's background, a bar along an edge, a dock, an overlay, a banner. On Wayland that is a layer-shell surface (our renderer already has support for it underneath); on macOS, where the pieces are only prototyped in the canvas, there is nothing to open. What a developer writes names no protocol and nothing of the renderer: the kind of surface, the edges it is attached to, the space it reserves, whether it takes the keyboard. Also here, because it is the same code (T238): a window carries its app's id on Wayland.

## Done when

- [ ] A written proposal of the interface (TSX and the Rust side), read by the coordinator before it is built: the kinds, the props, what happens on a platform or compositor without it.
- [ ] Built: a kit app opens a background surface, a bar with a reserved edge and an overlay; checked on Linux in the workflow against a compositor that offers layer-shell; a window's app id is set from the app's declaration and read back in a check.
- [ ] The first shell piece: a small kit app that draws the desktop's background (a wallpaper from a file, or a color), run under our compositor on the dev image in a VM with the canvas's window over it (with T241); pictures read by the coordinator.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:45Z started
