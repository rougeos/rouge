---
id: T810
title: Compositor: the wallpaper as a picture, with no program of its own
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T13:01Z
---

## Goal

The largest single cut of T323: the background is a program of its own today, 183 MB on the test PC, to draw a gradient.

The compositor shows the wallpaper as a picture instead, painted once by the painter it already runs for window frames, and again when the wallpaper, the screen or the scale changes. The owner was told with the question of T323 that a wallpaper on the desktop is then not animated, while the lock screen's still can be, and answered without objecting (D236).

## Done when

- [ ] The compositor draws the wallpaper from a picture on every screen and scale, with the rounded areas as today; checked on both renderers
- [ ] The blur behind windows and the wallpaper's tint (T612) read the same picture
- [ ] No background program runs in the session; memory before and after measured on the test PC

## Log

- 2026-12-23T12:37Z T810, the design in short (reading only, nothing written):
  - 1. Who paints: the painter that runs already, with a new kind of piece, wallpaper, in version 2 of its protocol. The compositor asks for one picture a display, at that display's pixels. It opens no file, decodes nothing and is told no path.
  - 2. Where the picture comes from: the painter app reads which picture is chosen. Today that is ROUGE_WALLPAPER, as the background program does; later the desktop's settings. It covers the display and is cropped, as now.
  - 3. The gradient is the compositor's own, made in code from the same three colors. It is there from the first frame, before the painter is up, and whenever no picture is chosen or one cannot be drawn. A check compares it with kit's.
  - 4. A change of wallpaper: the painter says that its wallpaper changed, the compositor asks again, and the old picture stays until the new one has come. It then changes in one frame. A fade is a look, so the owner's to ask for.
  - 5. A change of display or scale: the old picture stretched to cover until the new one has come. One ask for each display; there is one display today.
  - 6. In the scene it is the lowest thing, under every layer, and opaque. The blur behind windows takes whatever is under a surface, so it reads the wallpaper with no change. The rounded corners stay above it. A press on it already counts as a press on the desktop.
  - 7. A picture that kills the painter: the painter draws the windows' frames too, and three ends in 60 s leave it stopped. So an ask for the wallpaper during which the painter ended is not repeated until the wallpaper changes, and the gradient shows.
  - 8. Its bounds: exactly the size asked, one shown and one coming for each display, outside the store of the other pieces (whose largest is 1,012 pixels a side), and more time to answer than their 5 s.
  - 9. The mean color (T612): worked out once in the compositor when a picture comes, for the whole picture, the gradient's too. How the tint gets it is T612's to say.
  - 10. Memory: the background's 183 MB go, one picture of the display comes (15 MB at 2560x1440). On OpenGL ES only the card's copy is kept. What the painter keeps after decoding a large picture is not known, and I measure it.
  - 11. What changes outside the compositor: the painter app and its protocol's side in kit; background.shell leaves the image (os/elements/kit/launcher.bst, os-coordinator). kit's tests use apps/shell-background as a piece, so it stays as their fixture until T808 has its own.
  - Not in it: color profiles, a wallpaper for each display, anything animated.
  - Sent to the coordinator, with two questions: whether the gradient is the compositor's own, and whether the painter is the right process to open the person's pictures. No code before the answer and before T764's findings are dealt with.
- 2026-12-23T12:37Z The coordinator accepted the design (message 5795), with these answers:
  - The gradient is the compositor's own, from the first frame, and the fallback. The check compares its three colors with kit's.
  - The painter decodes no picture. It opens the chosen file and hands it to the picture helper (T675, through @rouge-kit/pictures, T681), a sandboxed process that answers the pixels at the size asked and ends. A bad picture then ends the helper and not the painter.
  - A picture that failed is still not asked for again until the wallpaper changes.
  - Until the helper is on the image, the painter reads only a picture that ships with the image.
  - One frame for a change, no fade. The mean color is a number the compositor holds; who may learn it is written in the tint's design (T612).
- 2026-12-23T12:37Z What a rotation or a second display would change. Only one display, unturned, is built now.
  - A rotation: the ask is for the display's size as turned (width and height exchanged), and the picture is cropped anew. The old one is stretched to cover until it comes, as for a change of scale.
  - A second display: one ask and one kept picture for each, at its own pixels and scale; one mean color for each; a display that goes takes its picture with it. The compositor drives one display today, so its scene and its asks would first have to know which display they are for.
- 2026-12-23T12:39Z The tint's agent answered who reads the wallpaper's mean color (message 5812): the compositor alone, which draws the tinted fill itself, so no app is told anything of the wallpaper.
  - What T810 keeps for it: one number for each display, the mean of the whole picture, averaged in linear light and held as sRGB, the same for light and dark; the gradient's too. Drawing with it is T816's.
- 2026-12-23T12:53Z started
- 2026-12-23T12:53Z Started, brought forward for the tint, which the owner wants shipped (T612). In two parts, each landing by itself: first the gradient drawn by the compositor, with its mean color, and the background program gone; then a chosen picture through the painter and the picture helper.
- 2026-12-23T13:01Z Part 1 is written, f0233ede9 on kit/t810-wallpaper, not built yet: src/wallpaper.rs (the gradient, its mean color, the renderer's one kept copy), the scene's lowest element in every pass, --wallpaper gradient|none, the control socket's wallpaper, a step of the check on both renderers at 1, 1.75 and the shrink way, the README.
  - The check's other steps run with no wallpaper, so that one known color is behind their windows.
  - The mean color worked out separately is #5f5064.
