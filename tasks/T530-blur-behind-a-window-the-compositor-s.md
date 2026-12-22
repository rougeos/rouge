---
id: T530
title: Blur behind a window: the compositor's part of the material
status: in-progress
owner: t530-blur
area: kit
created: 2026-12-22
updated: 2026-12-22T15:46Z
---

## Goal

The owner settled one material for menus, bars, sidebars, window chrome, the menu bar and the dock (D226, task T061).

Inside a window, the material blurs what the window itself draws behind it. A real window's frame cannot show the wallpaper or the windows behind it: that picture belongs to the compositor, and nothing in ours blurs behind a window yet. Until it does, a window's own chrome draws the material's opaque form.

This task is the compositor's part and the framework's request for it (Q96): how a window marks the region that wants blur, what the compositor draws there on the gpu and on the cpu renderer, and what it costs per frame while a window moves.

## Done when

- [ ] A written design: the request a window makes, existing Wayland protocols considered, the cost measured on both renderers, what a machine without a gpu shows
- [ ] The owner has seen a real window whose chrome shows the wallpaper through, and said whether it is right
- [ ] Built and checked in the compositor's workflow, with both outside readers on anything a client can newly ask

## Log

- 2026-12-22T15:44Z The owner, 2026-12-22T15:41Z, in T061's thread: "The material, opaque. But we need the blur asap, so let's prioritize that." Moved to the front of the plan; an agent starts on it now: a short design, a first build the owner can see, then the checks.
- 2026-12-22T15:46Z assigned: t530-blur
- 2026-12-22T15:46Z started
