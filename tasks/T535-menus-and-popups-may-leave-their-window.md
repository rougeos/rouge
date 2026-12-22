---
id: T535
title: Menus and popups may leave their window: an overlay in a surface of its own
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-22
updated: 2026-12-22T15:51Z
---

## Goal

The owner, 2026-12-22, to the coordinator, after reading in the material's round (T061) why a menu is blurred by the app itself: "I don't think it should be a requirement that menus are drawn within window's edge. That's not how macOS works."

Today every menu, select list, popover and tooltip is drawn inside its window: near an edge it flips or shifts to stay inside (kit/docs/overlays.md, "Not built yet"). The core has no way to put an overlay in a surface of its own.

To design and build: an overlay that needs more room than its window gives opens in a surface of its own, placed against its anchor and free to leave the window, as on macOS. On our desktop that is a popup of the window (placed and dismissed by the compositor's rules, which exist); on macOS a child window.

It is also what the menu bar needs: a menu dropped from the bar cannot be drawn inside the bar (T430).

It meets blur behind windows (T530): outside its window a menu's material has only the compositor to blur what is behind it.

## Done when

- [ ] A written design: which overlays leave the window and when, the core's primitive, placement and flipping against the screen instead of the window, focus, keys and dismissal across surfaces, the submenu's safe triangle, shadows and the material, what macOS does
- [ ] Built on our desktop and on macOS, with behaviour checks on both; nothing of the renderer or of a windowing protocol in what a developer writes
- [ ] The owner has opened a menu that leaves its window on both systems and said it is right

## Log

- 2026-12-22T15:47Z started
- 2026-12-22T15:47Z assigned: t535-overlay-surfaces
- 2026-12-22T15:51Z Read the overlays doc, the core's and the backend's overlay code, and the renderer's popup host at our pin.
  - The renderer already has out-of-window popups: PopupHost, an xdg_popup on Wayland (grab, positioner with flip/slide/resize, reposition, nested chains, shadow insets, passive input), a non-activating NSPanel child window on macOS (flipped and clamped to the screen's visible frame, keys routed without making it key).
  - Each popup is its own child runtime with its own state type and a size fixed when it opens; our overlay subtree lives in the window's tree, with handlers bound to the backend's Host. That gap is the design's main question.
  - Popups hang off a toplevel only: none off a layer surface yet (the menu bar, T430).
