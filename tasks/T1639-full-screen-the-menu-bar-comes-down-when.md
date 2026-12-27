---
id: T1639
title: Full screen: the menu bar comes down when the pointer is at the top, games included
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T14:23Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T109
preview: canvas kit/t1639-bar-crops: Menu bar over full screen (try it)
---

## Goal

Over an app in full screen the menu bar comes down when the pointer is at the very top of the screen, whatever the app is.

The owner, 2026-12-26, on T1276: "on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you from interacting with core OS features)."

It is a second way back beside the one key that always leads to the desktop (T107), and part of the rule that nobody can get stuck in an app (T109).

To settle on a page of one screen first:

- How long the pointer rests at the top, or how far it goes on pushing, before the bar comes, so that an app's own controls at the top edge stay usable.
- The app's own title bar and the menus under the bar, as on a Mac.
- A game that has taken the pointer: it has no place on the screen then. What pushing upwards means there, or whether only the key leads back.
- The app goes on drawing below the bar, at its own size.
- What it costs: a full screen app that the card shows directly is drawn by us for as long as the bar is down.
- Touchpad gestures and several screens.

## Choice

Is this the movement you meant?

1. Yes
2. Not yet, I say what to change

## Thread

- 2026-12-26T17:07Z agent, iteration 1: Push the pointer to the top of the screen: the menu bar comes down over the app. Move away and it goes.
  - Under the screen you can change what is shown, how long the bar waits, whether the app moves down with it or is covered, and the button that leaves full screen.
  - In the game the pointer is taken, so the bar comes with a key: hold Escape here; the real key is not chosen yet.
  - With Reduce Motion the bar appears at once for now.
  - your turn: try it, then answer the question
- 2026-12-27T13:21Z owner: Why can't we track the pointer even in a game?
- 2026-12-27T13:22Z agent: We can: the desktop still hears every movement of the mouse. What a game that holds the pointer takes away is the place.
  - In a game that shows a pointer (a strategy game, a card game) it works as everywhere: push to the top and the bar comes. The question is only about games that take the pointer away, as shooters do.
  - There is no pointer on screen: each movement turns the view. Pushing the mouse forward is looking up.
  - We could count the movements ourselves and keep a hidden pointer. It would reach the top whenever you look up at the sky for long enough, and nothing on screen would show how close you are.
  - So the choice is between the key that always leads back, and also a long push upward, which may come in the middle of play. I lean to the key only.
  - The preview's game asks for a held Escape to stand for that key.
- 2026-12-27T13:25Z owner: I agree we need a key. That key can also work outside of fullscreen mode, to maybe open the first menu to the left, so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was.
  - For games: if it has a cursor we could keep it working when pushing at the top. When no cursor (FPS) only the shortcut keys would work.
- 2026-12-27T13:33Z agent: Agreed, and noted as you wrote it: a game with a pointer gets the bar at the top, a game without one by the key only.
  - The key opens the first menu in any mode, with the arrows and Escape giving focus back: noted as you wrote it (T1790), and you can try it in the next preview.
- 2026-12-27T14:22Z agent, iteration 2: As you described it: the picture stands still, and the black bar comes down with the desktop's rounded corners, cropping it. When the bar goes, the corners go up with it.
  - A game that keeps the pointer works like the film: push it to the top.
  - Push the pointer to the top. Control and the period open the first menu (a stand-in key): arrows move, Escape closes.
  - The game shown here takes the pointer away, so only the key works there.
  - Reduce Motion is a switch under the screen: a preview cannot read your Mac's setting yet.
  - your turn: try it, then answer the question

## Done when

- [ ] A page of one screen says when the bar comes and goes, over ordinary apps and over a game that holds the pointer
- [ ] The owner has seen it move and said that it is right
- [ ] Checked on our compositor: an app in full screen cannot keep the bar away, and gets no press that was meant for it
- [ ] A decision record, as it is a rule for every app

## Log

- 2026-12-26T16:31Z started
- 2026-12-26T16:31Z The page of one screen is written (desktop/compositor/docs/proposals/menu-bar-over-full-screen.md, on kit/t1552-nobody-there until it lands).
  - Proposed: the bar comes after 0.15 seconds with the pointer on the top row, slides over the app without telling it, goes 0.3 seconds after the pointer has left, and holds a button that leaves full screen.
  - In a game that holds the pointer, the key that always leads back brings the bar.
  - Next: a preview to try, then the owner's round.
- 2026-12-26T16:32Z started
- 2026-12-26T16:41Z Preview built on kit/t1639-full-screen-bar (dbc421dba): the desktop prototype's black bar over a film, a library and a game. Off-screen pictures look right; next the movement on a hosted runner.
- 2026-12-26T16:56Z The preview's movement was read on a hosted runner: 29 of 29 in a plain window (gh-51977950258) and 9 of 9 in the focused canvas, zoomed too (gh-51978399656). With Reduce Motion the bar lands at once, without a fade. Sent to the coordinator to look at.
- 2026-12-26T17:04Z Three changes asked by the coordinator are in (d51038a83): the app can move down with the bar (a fourth switch, the default), the menu's items are drawn usable, the first switch is called Shown.
  - Hosted run gh-51979150328: 34 of 34 and 9 of 9 in the focused canvas; app and bar at most 0.03 pt apart while moving.
- 2026-12-26T17:04Z preview: canvas kit/t1639-full-screen-bar: Menu bar over full screen (try it)
- 2026-12-26T17:07Z asked: Is this how the menu bar should come over full screen apps? (1: Yes, and the app moves down with the bar; 2: Yes, and the bar covers the app's top; 3: Not yet, I say what to change)
- 2026-12-26T17:07Z Iteration 1 posted with the question; preview set on kit/t1639-full-screen-bar (62745a89b, with main's latest canvas fix; gh-51979766730 9 of 9).
- 2026-12-27T13:20Z answered: option 2 (Yes, and the bar covers the app's top); This will work like the notification center: the rounded corners of the desktop come down, cropping the content instead of moving it.
- 2026-12-27T13:20Z The owner answered iteration 1's question on 2026-12-27 at 13:20Z: option 2, "Yes, and the bar covers the app's top", with these words:
  - "This will work like the notification center: the rounded corners of the desktop come down, cropping the content instead of moving it."
  - Next: iteration 2 on kit/t1639-bar-crops from main.
- 2026-12-27T13:22Z The owner in the thread, 2026-12-27T13:21Z: "Why can't we track the pointer even in a game?" Answered in the thread: the movements are heard, the place is what is missing; key only, or also a long push upward.
- 2026-12-27T13:25Z The owner in the thread, 2026-12-27, settled the key and games:
  - "I agree we need a key. That key can also work outside of fullscreen mode, to maybe open the first menu to the left, so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was."
  - "For games: if it has a cursor we could keep it working when pushing at the top. When no cursor (FPS) only the shortcut keys would work."
- 2026-12-27T13:33Z Replied in the thread on the coordinator's word: the key outside full screen is T1790. Iteration 2 gets one key that opens the leftmost menu, in place of the held Escape.
- 2026-12-27T13:53Z Iteration 2 is pushed on kit/t1639-bar-crops (25d890375): the app stands still and bar and corners come down as one, with the stand-in key and a Reduce Motion switch.
  - Hosted run gh-52117448067: 65 of 68; the three failures were faults in the trial's pixel reading (pointer counted as app pixels). Run again as gh-52118580655.
- 2026-12-27T14:22Z Iteration 2 checked: hosted run gh-52120822559, 71 of 71, on kit/t1639-bar-crops (11b4ab34d).
  - In every drawn frame the corners hang from the bar and the app's box does not move; on the still library no app pixel below the bar's edge changes.
  - The film draws flat on the hosted runner, so its moving picture was not judged there. Sent to the coordinator before posting.
- 2026-12-27T14:22Z preview: canvas kit/t1639-bar-crops: Menu bar over full screen (try it)
- 2026-12-27T14:23Z asked: Is this the movement you meant? (1: Yes; 2: Not yet, I say what to change)
- 2026-12-27T14:23Z Iteration 2 posted with the question, preview set on kit/t1639-bar-crops (11b4ab34d), after the coordinator's look.
