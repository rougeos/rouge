---
id: T2747
title: Dock: a review of the pressed look of folders and windows
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:40Z
preview: canvas kit/t2747-dock-pressed: Desktop/Dock/Dock, pressed (T2747): try it; Desktop/Dock/Dock, pressed (T2747): pressed, focused, folder open
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "The pressed state for a folder or window in dock is not good (too small). Let's have a task to review."

## Thread

- 2026-12-30T11:46Z agent, iteration 1: Three looks for a pressed item in the dock, beside today's: an app, a folder, a window's picture and a plain window.
  - A, a plate round it: a gray plate, larger than the item, and the item itself does not change. An open folder keeps a lighter plate, and the keyboard's ring has the same shape.
  - B, the picture fades. C, the picture draws in: it fades and gets a little smaller.
  - I would take A: it is the same size for every item, which was the trouble with folders and windows. In light, B and C look like something that cannot be used.
  - Your turn: A, B or C?
- 2026-12-30T23:32Z owner: Let's go with option B, but the keyboard focus outline should be like A's.
  - But before I make a final call, let me actually try the interactions instead of showing only fixed images.
- 2026-12-30T23:33Z agent: B it is, with A's keyboard outline. Next you get a dock you can use, not pictures: press and hold, drag off, open a folder, and go through it with the keyboard. I post it here when I have tried it.

## Done when

- [ ] The owner has seen the pressed look of an app, a folder and a small window picture in options, and chosen one
- [ ] The chosen one is in the dock, with the keyboard's focus and an open folder card looking right beside it

## Log

- 2026-12-30T07:27Z started
- 2026-12-30T07:32Z Three options drawn on the canvas beside today's look (a plate round the item; the picture fades; the picture draws in), with the keyboard's focus and an open folder card. For the coordinator to look at first; nothing in the dock is changed.
- 2026-12-30T11:39Z Every option on one picture, with today's, light and dark. The one this agent would take: A, the plate. It reads the same on an app, a folder and a window picture, and matches the open folder card and the keyboard's ring; B and C fade the picture, which in the light appearance looks like something that cannot be used.
- 2026-12-30T11:46Z preview: canvas kit/t2745-pressed: Dock, pressed (T2747): today; Dock, pressed (T2747): A, a plate round it; Dock, pressed (T2747): B, the picture fades; Dock, pressed (T2747): C, the picture draws in
- 2026-12-30T23:33Z The owner in the thread, 2026-12-30: "Let's go with option B, but the keyboard focus outline should be like A's." and "But before I make a final call, let me actually try the interactions instead of showing only fixed images."
  - Next: the dock itself with B and A's outline, live in the preview. The final word comes after that.
- 2026-12-30T23:36Z Delegated agent: B and A's keyboard outline go into the dock on kit/t2747-dock-pressed (from kit/joint-83), with a dock to try in the preview.
  - The compositor draws a minimized window's picture and can only darken it, so its fade needs a small change there too.
- 2026-12-30T23:40Z preview: canvas kit/t2747-dock-pressed: Desktop/Dock/Dock, pressed (T2747): try it; Desktop/Dock/Dock, pressed (T2747): pressed, focused, folder open
