---
id: T1639
title: Full screen: the menu bar comes down when the pointer is at the top, games included
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-31T05:25Z
parent: T109
preview: canvas kit/t1639-key: Menu bar over full screen (try it)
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

Menu bar over full screen: build it this way?

1. Yes, build it
2. Not yet, see my note

## Answer

- 2026-12-31T01:23Z option 2: Not yet, see my note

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
- 2026-12-28T09:26Z owner: Yes, that's better. But also: the rounder corners should also apply in full screen (we might make it a setting later, but not for now).
- 2026-12-28T09:27Z agent, state: working on it: the corners in full screen too
- 2026-12-28T09:52Z agent, iteration 3: The corners are there in full screen too: all four, with the bar away. The top two go down with the bar.
  - With rounded corners over it, the desktop has to draw every picture of a film or a game itself, which costs a little battery.
  - your turn: try it, then answer the question
- 2026-12-28T10:54Z owner: In a game, we still keep the key that opens the first app menu item (Film in this case).
  - As a different task: make it so that the app toolbar of our own kit can also go down like on mac when the menu appears.
- 2026-12-28T11:48Z agent, iteration 4: The app's name in the bar (Film, Library, Game) is now the app's own menu: Settings, Hide, Quit.
  - Control and the period open it, in a game too. Arrows move between the menus. Escape closes it, and you are back in the game.
  - The toolbar coming down with the menu bar is its own task, not in this preview.
- 2026-12-31T01:23Z owner: CTRL+, dosn't work in this example. Can you fix?
  - Also, make sure to create a task for Kit to track moving down the top toolbar when in fullscreen when the menu bar moves down.
- 2026-12-31T01:25Z agent, state: Working on it: making the key work in the preview, with the comma and the period both. Your other task exists: T2366, our own apps' toolbar comes down with the menu bar in full screen.
- 2026-12-31T01:43Z agent, iteration 5: Control and the comma work now, in the film, the library and the game. Close the preview if it is open, then press Open Preview.
  - It listened only for Control and the period. Both open the app's menu now, and Escape closes it, wherever you clicked last.
  - They stand in for the real key, which is not chosen yet (T1790).
  - This was tried with real keys on Linux, not in a window on a Mac.
  - Your other wish has its task: T2366, our own apps' toolbar comes down with the menu bar.
  - your turn:
  - 1. Is this right to build?
  - 2. Rounded corners in full screen mean that the desktop has to draw every picture of a game itself. Shall they go away while game mode is on, so that a game gets its full speed? (my pick: yes, only then)
- 2026-12-31T01:48Z owner: Logic and key all are good. Ship it.
- 2026-12-31T01:49Z agent: Thank you. It is being built into the desktop now.
  - I told you something wrong: the real key is chosen already. It is Control-Escape, and it opens the menus of the bar from any app since the 65th build. The comma and the period were only for the preview, since many apps use Control and the comma for their own settings.
  - In full screen, and in a game, Control-Escape will bring the bar down and open the app's menu, as you tried it.
  - The rounded corners go away only while game mode is on. Write here if you want another key, or the corners in games too.

## Done when

- [ ] A page of one screen says when the bar comes and goes, over ordinary apps and over a game that holds the pointer
- [x] The owner has seen it move and said that it is right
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
- 2026-12-28T09:26Z answered: option 2 (Not yet, I say what to change)
- 2026-12-28T09:27Z The owner in the thread on iteration 2: "Yes, that's better. But also: the rounder corners should also apply in full screen (we might make it a setting later, but not for now)."
- 2026-12-28T09:28Z Iteration 3 built on kit/t1639-bar-crops: all four of the desktop's corners stay in full screen, the top two go down with the bar. Off-screen pictures look right; no hosted run until the design is said to be right.
- 2026-12-28T09:52Z asked: The corners stay in full screen. Is it right, to be built? (1: Yes, build it; 2: Not yet, see my note)
- 2026-12-28T09:52Z Iteration 3 posted with the question on the coordinator's word (kit/t1639-bar-crops 0326ab201).
  - On the yes: the decision record (with the answer in it, no setting for now), then the compositor's build, with a plan to the coordinator first.
- 2026-12-28T10:55Z answered: option 2 (Not yet, see my note)
- 2026-12-28T11:04Z The owner in the thread, 2026-12-28T10:54Z (iteration 3: "Not yet, see my note"):
  - "In a game, we still keep the key that opens the first app menu item (Film in this case)."
  - "As a different task: make it so that the app toolbar of our own kit can also go down like on mac when the menu appears."
  - What the key does today, bar away, in the film, the library and the game alike: it brings the bar with File open. The app's name is plain text there, not a menu, so the key cannot open it.
- 2026-12-28T11:10Z Iteration 4 built (kit/t1639-bar-crops 161bb6a08): the app's name is its own menu and the key opens it, the same in the film, the library and the game. 68/68 node tests (iteration 3 had gone out with the structure test failing; repaired here). Hosted run gh-52282584236 checking; not posted yet.
- 2026-12-28T11:48Z asked: Menu bar over full screen: build it this way? (1: Yes, build it; 2: Not yet, see my note)
- 2026-12-28T11:48Z preview: canvas kit/t1639-bar-crops: Menu bar over full screen (try it)
- 2026-12-28T11:48Z Iteration 4 posted with the question, preview set on kit/t1639-bar-crops (161bb6a08).
  - The key opens the app's menu, under its name, in the film, the library and the game, with arrows and Escape.
  - Checked on a hosted runner: gh-52286745045 passed, 71 of 71, on the same change applied to current main (kit/t1639-trial, 053eaf479; a trial, not a check). Pictures of the film and the game with the key looked at.
- 2026-12-28T12:46Z Handoff: nothing open but the owner's answer to iteration 4. Branch kit/t1639-bar-crops at 161bb6a08.
  - Left on a yes: the decision record, then the compositor plan to the Kit coordinator before any build.
- 2026-12-29T03:16Z For the owner, beside the question that is open here: rounded corners over a full screen app mean that the desktop draws every picture of it. So a game's pictures can then never go straight to the screen, which game mode asks for (T1961, item 3). The thread said only that it costs a little battery.
  - The coordinator's lean: corners in full screen as asked for, but none while game mode is on.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-31T01:23Z answered: option 2 (Not yet, see my note)
- 2026-12-31T01:43Z Comma and period both open the first menu now (kit/t1639-key 54529b6c26, main merged in). Cause: the preview listened for the period only.
  - Hosted trial gh-52880383903 in the focused canvas, real keys: 55 of 55 (just opened, after a click in the picture, after its own controls, from the thread's text field, again after Escape; film, library, game).
  - On the Mac only what AppKit says of the two keys with Control was read (in memory, no window): the comma and the period arrive as themselves.
- 2026-12-31T01:43Z preview: canvas kit/t1639-key: Menu bar over full screen (try it)
- 2026-12-31T01:43Z Iteration 5 posted at 54529b6c26 (kit/t1639-key, main merged in), looked at by the coordinator. The preview listened for Control and the period only; the owner had pressed the comma. Both work (gh-52880383903, 55 of 55 with real keys on Linux).
- 2026-12-31T01:49Z The owner, 2026-12-31 01:48Z, on iteration 5: "Logic and key all are good. Ship it." The build starts on kit/t1639-bar-build, over the 83rd build.
  - The real key is Control-Escape (T1790, on main). The thread had said that it was not chosen: corrected.
  - The coordinator's choice, told to the owner: no rounded corners over a full screen app while game mode is on.
- 2026-12-31T01:49Z checked: The owner has seen it move and said that it is right
- 2026-12-31T01:57Z Phase 2 (build): page, record D488 and its row, the compositor's build (full_screen_bar.rs) and checks are on kit/t1639-bar-build. Nothing is asked of apps or of the bar program; no new protocol or name. Checking on hosted runners now.
- 2026-12-31T02:34Z Hosted arm64 run of the changed checks green: clippy both ways, the headless steps on both renderers, scanout check 47/47 (bar away: app's picture direct; bar down: composed; back within two frames). The key over a full screen app now opens the app's menu (the bar program, the feed's front window says full screen). Full desktop and kit runs started at 08888674ca.
- 2026-12-31T03:26Z Phase 2 built, at kit/t1639-bar-build 25736da5ab. Desktop run 52887281104 (08888674ca) green on arm64 and x86_64, scanout and clippy included. Kit run 52889609211 (eb143747a8): every arm64 job green, x86_64 still running. 16 faults and 3 scanout faults each seen red (gh-52885472319), the feed's full screen word too (gh-52890543031). Pictures of the real bar over a film-like window taken, light and dark. Not built: the preview's Leave Full Screen button in the bar. Not landed.
- 2026-12-31T03:26Z Read by the coordinator at 25736da5ab: the pictures are as approved, but the button that leaves full screen, which stood before the app's name in the approved preview, is missing. It is being added; then it goes into the 84th build
- 2026-12-31T03:52Z Leave Full Screen button built and pushed: kit/t1639-bar-build 0eb170ad11, kit/joint-84 7dd57f7833 merged.
  - Checked at 3f131dcd55: gh-52895327016 (arm64) and gh-52895330807 (x86_64) green: clippy, 812 unit tests, changed headless steps, scanout 47/47. Pictures redrawn with the button (gh-52895354899).
  - Still running: gh-52895334861 (the button's compositor faults), gh-52896093020 and gh-52896098795 (menu bar and key checks plus their faults, arm64 and x86_64). Read those three.
  - Earlier kit run 52889609211 x86_64: one red, conformance-frames first-frame.entries on Components/Pages/Pages: thumbnails and scrolling.
- 2026-12-31T04:21Z State for a pick-up: head 1b3b20b5bd (kit/t1639-bar-build, pushed, joint-84 merged). Button built; compositor side green on arm64 and x86_64 and its faults seen red, but for the separate locked check, which cannot go red alone (a lock already forgets the press).
  - Menu bar program part: gh-52896093020 showed its three full screen checks failing as a fault of the check (its full screen window never had the keyboard). Fixed at 1b3b20b5bd; read gh-52899707772 (arm64, with faults) and gh-52899717826 (x86_64) before landing.
- 2026-12-31T04:38Z Read whole by the coordinator and accepted. Left before it joins the 84th build: the merge with the pointer's hold (T1672): a locked pointer does not bring the bar, a confined one does. As approved ("Escape closes it, and you are back in the game"), a game gets its hold back with no new click after the key's menu; that part is built in T1672
- 2026-12-31T04:55Z Hand-in for the 84th build: merged kit/joint-84 (a447306d9e) as b06eba2df5; the bar's pointer-held seam is now hold.is_locked() (a confined pointer reaches the bar).
  - Compositor at b06eba2df5, both processors: 812 unit tests, clippy (both feature sets), full_screen_bar, game_mode, pointer_hold, app_menus, lock_key_out all green (gh-52903169580 arm64, gh-52903174757 x86_64).
  - New lock/confine checks seen red (gh-52903179814): seam=false fails 5, seam=is_held() fails 3.
  - The fault that drops the explicit session-lock check in the button's word cannot go red alone: a lock already forgets the person's press, so the press test refuses first; the explicit check is a second guard.
  - Menu key runs at 43bf4b1e51: the-button-goes-as-the-app-leaves was the check's own flaw (the probe window kept its screen-sized picture); fixed at 51a84680a6, runs now.
- 2026-12-31T05:18Z Menu key runs at 51a84680a6, both green on the three full screen checks, menu-key.bar, shell-menus part, 58 node tests, structure: gh-52904679837 (arm64; button-stays fault red as it should be) and gh-52904698877 (x86_64). Their tsc=127 was a missing install in the job, not a type error; typecheck rerun in gh-52907082616.
- 2026-12-31T05:23Z State at handover. Head of kit/t1639-bar-build: the branch's last commit (stuck apps canvas fake) after 7537041d85.
  - Proven: joined in kit/joint-84 at bb5dcd60b0; compositor steps green on both processors there; the menu key runs gh-52904679837 (arm64, button-stays fault red) and gh-52904698877 (x86_64) green.
  - Going: gh-52907638046 (arm64: full_screen_bar with the new locked-pointer menu visit checks, both renderers, then the fault with hold_lends() taken out) and gh-52907642104 (x86_64, green only). NOT yet proven: the new checks.
  - Found: typecheck at 7537041d85 failed on stuckApps.canvas.tsx (fake lacked isFullScreen, onLeaveFullScreen; this is also in kit/joint-84); fixed in the head commit, not rerun.
  - Next: read the two runs (os/tools/hosted log ID), expect the Escape case red under the fault; the coordinator merges the head; one typecheck.
- 2026-12-31T05:24Z gh-52907642104 (x86_64, 7537041d85) green: both new cases pass on both renderers (the lock goes for the menu, Escape gives it back with no press, a press on a row does not). Left to read: gh-52907638046 (arm64 and the hold_lends fault).
- 2026-12-31T05:25Z Joined whole in kit/joint-84 (a795d1ac9b), the added check included. The final runs of the 84th build: desktop 52907615849, kit 52908073835
