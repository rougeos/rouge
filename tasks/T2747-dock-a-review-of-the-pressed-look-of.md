---
id: T2747
title: Dock: a review of the pressed look of folders and windows
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T06:59Z
waiting: the owner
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
- 2026-12-31T01:08Z agent, iteration 2: A dock you can use: B's fade when pressed, with A's outline for the keyboard.
  - Open "Dock, pressed: try it". Press and hold any item, drag off it, open the folder, open an app, bring the two windows back. Start Over sets it back.
  - Press the button "Focus the Dock" for the keyboard: arrows, Return to open, Up for the menu, Escape to leave. macOS may take Control-F3 for itself, so use the button.
  - An open folder stays faded for as long as it is open.
  - The outline is quiet, as in A: pale on the light dock, dim amber on the dark one.
  - Opening with Return shows no fade, only the opening itself.
  - The window's picture here is a stand-in. On the real desktop the compositor draws it, and it fades the same way.
  - your turn: Is this the one? And is the outline strong enough?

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
- 2026-12-31T01:07Z Delegated agent: the dock to try is ready on kit/t2747-dock-pressed (5c8e908714), for the coordinator to check before the owner.
  - In the dock: a pressed item's picture fades to half (app, folder, window picture, launcher); dragging off takes the fade away; the keyboard's ring is A's, round the tile.
  - A minimized window's picture needed a small change in the compositor and the kit (the picture's 'shade' is now 'fade').
  - Tried in the focused canvas on a hosted runner at 1x and 2x, light and dark, with real input; Control+wheel zoom checked in a run of its own.
  - Dock behaviour part (hosted arm64): 19 checks fail without this change too (at b02f3028); 5 more fail with it, all on the old look (2 expect darkening, 3 sample the old ring's place). Left for after the owner's word.
  - The preview needs no build: the Mac module is already made.
- 2026-12-31T06:59Z From T2613: the owner was asked there where the keyboard's ring in the dock should be, and wrote: "I already provided feedback on this elsewhere." That is the word given here: "the keyboard focus outline should be like A's", so around the item and not inside its edge. The ring's place is settled with this task.
