---
id: T622
title: Windows: an app window with no title bar blends into the window behind at its top edge (light)
status: in-progress
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T06:30Z
waiting: the owner
preview: canvas kit/t622-window-edge: Window edge: an app window over another (compare)
---

## Goal

The owner, 2026-12-22, on the laptop's trial, as relayed by the Mac coordinator: "On the window with a title bar, the shadow does its job and it properly stands out from the window behind it. With the other window, that's not the case, and the two windows almost blend with one another at the top."

Read in the source by the Mac coordinator and confirmed by the kit coordinator: in light mode the window's shadow has no outline (it is transparent in light, 90% black in dark) and falls 18 pt downward, so above a window's top edge it is very faint. A window with the compositor's title bar gets a hairline from the bar; an app window that draws its own header gets none, since its frame's edge is turned off on the assumption that something else draws it. Two light grays then meet with nothing between them.

A visual change: designed with the owner first.

## Thread

- 2026-12-23T05:59Z agent, iteration 1: Iteration 1: the window edge, today beside three candidates
  - Look at the front window's top edge where it crosses the back window's sidebar (the same gray as its header): Today, then A, B and C, in light; flip the canvas to dark too.
  - A: an outline of 1 pt at 10% in the light shadow, as dark mode already has in black at 90%. B: the frame's own hairline turned on for app windows. C: a second, tight shadow all round, 3 pt at 20%. Each slider is live.
  - My pick is A: it reads at scale 1 and 2 without looking like a drawn border, and it is one value in the window shadow token, so the compositor draws it around every window, whoever draws its bar. C would reach every window the same way; B would reach only our own apps' windows, not another maker's.
  - Windows with the compositor's title bar would get A or C as well, outside their bar's hairline (a soft line outside a crisp one, not a doubled line). Dark is unchanged by A and C; B adds a light rim inside in dark.
  - your turn: which one (A, B or C)? If A or C, is the opacity right (and A's width, 1 pt or 0.5 pt)? Should a window without focus get the same, or a little less?
- 2026-12-23T06:18Z owner: I remember previous window previews, when I was exploring materials, that had a border already. Where has that gone?
- 2026-12-23T06:18Z agent, state: seen
- 2026-12-23T06:22Z agent: It has not gone: it is the frame's own hairline (0.5 pt, line-2), and the materials desktop still has it, because its windows are drawn by the canvas (Files and Messages with their frame drawn, as a window with a title bar from us is). That is option B in this entry.
  - What lacks it is an app's own window, opened without a title bar (the Tasks app on the laptop): the window frame turns its hairline off there, since on macOS the system draws that window's edge; on our compositor nothing draws it yet, so the edge is gone. Today in the entry shows that case.
  - So B brings back exactly the border you saw, for our own apps' windows. A and C are drawn by the compositor around every window instead, a little softer. Your turn: B, the border you remember, or A or C?
- 2026-12-23T06:29Z agent: A correction to what I wrote about reach: I said A and C are drawn around every window. I have now read the compositor's code, and that is too wide.
  - They reach every window whose shadow our compositor draws: those with our title bar, whoever makes the app, and our own apps without one (the Tasks app). A window from another maker that draws its own frame and shadow gets neither A nor C, and B does not reach it either.
  - So for the windows you saw blend, A, B and C all work. The difference left is the look, and that A and C also touch windows that already have our title bar.
  - Your turn, the same question: B, the border you remember, or A or C?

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
- 2026-12-23T05:58Z preview: canvas kit/t622-window-edge: Window edge: an app window over another (compare)
- 2026-12-23T05:58Z The coordinator looked at the entry's pictures (the whole entry in light at scale 2, and the four top edges zoomed, light and dark): the scene shows the fault as the owner described it (Today: the front window's top edge is lost over the back window's sidebar), and A, B and C each separate it. The preview is set: branch kit/t622-window-edge, entry "Window edge: an app window over another (compare)".
  - The agent's pick is A at 1 pt and 10%: one value in the window shadow's light outline, drawn by the compositor for every window.
  - Not verified: the sliders live, Linux, the laptop's scale.
- 2026-12-23T05:59Z Iteration 1 posted to the thread after the kit coordinator looked at the pictures and set the preview
  - asked: A, B or C; the opacity and A's width; the same or a little less for a window without focus
  - waiting on the thread (up to 90 minutes this pass)
- 2026-12-23T06:22Z The owner asked in the thread, 2026-12-23: "I remember previous window previews, when I was exploring materials, that had a border already. Where has that gone?"
  - answered: that border is the frame's own hairline (option B), still on drawn frames such as the materials desktop's; an app's own window with no title bar has it turned off (macOS draws that edge; our compositor does not yet)
  - asked again: B, A or C
- 2026-12-23T06:29Z Correction, posted to the thread: A and C do not reach "every window, whoever draws its bar", as I had written there and to the coordinator without reading the compositor
  - read in desktop/compositor/src/frames.rs (frames_prepare): the shadow piece is drawn for a window with our server frame and for one that declared its shape (our apps with no title bar); a client that draws its own frame gets none
  - the same function always asks for the shadow piece in light (Appearance::Light), so on the compositor today a dark window has the light shadow, without dark's outline: A or C would show there in dark too, until it asks for dark
  - the plain shadow made in code, used while there is no piece, has no outline
  - this needs settling before the third "Done when" item is built
- 2026-12-23T06:30Z The coordinator, on the agent's reading of the compositor: "every window" in the third Done-when item means every window our compositor draws a shadow for, that is our server frame and our own apps without a title bar. Another maker's window that draws its own frame keeps its own edge.
  - Two faults found on the way are fixed with whichever option is chosen: the compositor always asks for the light shadow, also for a dark window, and its fallback shadow has no outline.
