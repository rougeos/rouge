---
id: T622
title: Windows: an app window with no title bar blends into the window behind at its top edge (light)
status: in-progress
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T05:45Z
---

## Goal

The owner, 2026-12-22, on the laptop's trial, as relayed by the Mac coordinator: "On the window with a title bar, the shadow does its job and it properly stands out from the window behind it. With the other window, that's not the case, and the two windows almost blend with one another at the top."

Read in the source by the Mac coordinator and confirmed by the kit coordinator: in light mode the window's shadow has no outline (it is transparent in light, 90% black in dark) and falls 18 pt downward, so above a window's top edge it is very faint. A window with the compositor's title bar gets a hairline from the bar; an app window that draws its own header gets none, since its frame's edge is turned off on the assumption that something else draws it. Two light grays then meet with nothing between them.

A visual change: designed with the owner first.

## Done when

- [ ] A compare entry: two overlapping app windows with no title bar, light and dark, today beside two or three candidates (an outline in the light shadow, as dark mode and macOS have; the frame's own hairline for app windows; a lighter upward shadow), on the wallpaper and on a window behind
- [ ] The owner has chosen in the thread
- [ ] Built where it belongs (every window, whoever draws its bar), checked on our compositor with a picture of the top edge at scale 1, 1.75 and 2, landed; the Mac coordinator told for a look on the laptop

## Log

- 2026-12-23T05:37Z started
- 2026-12-23T05:45Z Compare entry written on kit/t622-window-edge (not pushed yet)
  - "Window edge: an app window over another (compare)", Prototypes/Windows, in kit/apps/prototypes/windows/ (windowEdge.canvas.tsx, edgeScene.tsx, edgeWindow.tsx)
  - three app windows with their own header (Files and Messages as isAppWindow) on the wallpaper, light and dark lines; Today, A (outline in the light shadow), B (the frame's hairline), C (a tight shadow all round), with sliders for A and C
  - nothing outside the entry changed; type check and the structure, style and spelling checks pass
  - the branch's native module is building for the off-screen pictures
