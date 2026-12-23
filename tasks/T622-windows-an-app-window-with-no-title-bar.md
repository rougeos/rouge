---
id: T622
title: Windows: an app window with no title bar blends into the window behind at its top edge (light)
status: in-progress
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T05:58Z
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
- 2026-12-23T05:58Z Stage 1 entry pushed: kit/t622-window-edge at fa1856ca2 ([skip ci], signed)
  - entry "Window edge: an app window over another (compare)", Prototypes/Windows; the four options two by two, light and dark following the canvas's appearance (the snapshot's 1940 by 1100 holds no more)
  - starting values: A an outline of 1 pt at 10% (reads at scale 1 and 2 without looking drawn; 14% and up reads as a border); C 3 pt at 20% (12% barely shows)
  - off-screen pictures at scale 1 and 2 read at the top edge, light: today the front header (229) meets the darkened ground behind (211 to 213) with nothing between; A a line at 189 to 190 outside; B a line at 168 to 169 inside (a full pixel at scale 1 too); C a soft ramp to 193 to 196
  - dark: today, A and C identical (the black outline at 2); B adds a light rim at 68 inside
  - reported to the kit coordinator; waiting for the preview to be set before posting the iteration
