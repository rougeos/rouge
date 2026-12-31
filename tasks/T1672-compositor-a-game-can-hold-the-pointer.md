---
id: T1672
title: Compositor: a game can hold the pointer and read the mouse's own movement
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-31T06:13Z
parent: T1668
---

## Goal

A game that is played with the mouse can hold the pointer and read how far the mouse moved.

In a 3D game the mouse turns the view. For that the pointer must not stop at the edge of the screen, and the game must hear the mouse's own movement and not a place on the screen.

Linux has two standard interfaces for it (pointer-constraints and relative-pointer). Our compositor offers neither, so such games cannot be played today, whatever store or anti-cheat they come with. Drawing and 3D programs use the same two.

It was found by the reading on games (T1668). Offering an interface to sandboxed apps by default is the owner's ruling, one at a time (D184).

## Choice

May a game hold the mouse pointer?

In a 3D game the mouse turns the view. For that the pointer has to disappear and stay in the game, and the game reads how far the mouse moved. Our desktop does not allow this yet, so no such game can be played. Drawing and 3D programs need the same.

The rules I propose:
- Only the window in front may do it, and only after you have clicked in it.
- You always get the pointer back: every key that leads out of an app still works, and so does switching to another window.
- The first time an app does it, a short line on the screen says how to get the pointer back. No question is asked.

What an app could do with it: it learns how the mouse moves while its own window is in front, which it nearly knows today. At worst it is a nuisance, and one key ends it.

The other ways:
- Only for games: safer against a nuisance, but a 3D program that is not listed as a game would not work.
- A question the first time: you decide for each app, but it comes up in the middle of a game's start.

Shall we allow it?

1. Yes, for every app, with these rules
2. Only for apps that our store lists as games
3. Ask me the first time each app wants it
4. Explain more

Lean: 1

## Answer

- 2026-12-31T00:18Z option 1: Yes, for every app, with these rules

## Done when

- [ ] The owner has ruled whether every app may be offered it, and when it may hold the pointer
- [ ] A test program turns its view without end, and the person can always get the pointer back

## Log

- 2026-12-27T05:05Z asked: May a game hold the mouse pointer? In a 3D game the mouse turns the view. For that the pointer has to disappear and stay in the game, and the game reads how far the mouse moved. Our desktop does not allow this yet, so no such game can be played. Drawing and 3D programs need the same. The rules I propose: - Only the window in front may do it, and only after you have clicked in it. - You always get the pointer back: every key that leads out of an app still works, and so does switching to another window. - The first time an app does it, a short line on the screen says how to get the pointer back. No question is asked. What an app could do with it: it learns how the mouse moves while its own window is in front, which it nearly knows today. At worst it is a nuisance, and one key ends it. The other ways: - Only for games: safer against a nuisance, but a 3D program that is not listed as a game would not work. - A question the first time: you decide for each app, but it comes up in the middle of a game's start. Shall we allow it? (1: Yes, for every app, with these rules; 2: Only for apps that our store lists as games; 3: Ask me the first time each app wants it; 4: Explain more)
- 2026-12-31T00:18Z answered: option 1 (Yes, for every app, with these rules)
- 2026-12-31T00:22Z started
- 2026-12-31T00:22Z The owner chose, 2026-12-31T00:18Z: "Yes, for every app, with these rules". It is recorded as D487, on the branch of the 83rd build.
- 2026-12-31T00:32Z Compositor half written on kit/t1672-pointer-lock (pointer_hold.rs, a small client, step pointer_hold); first hosted build running
- 2026-12-31T01:03Z Step pointer_hold passes on a hosted arm64 runner, pixman and gles (run gh-52874775918, about 7 s each); red proofs, clippy, tests and neighbouring steps running
- 2026-12-31T02:08Z Both processors: step green (arm64 gh-52880553212, x86_64 gh-52880572026), clippy and 811 tests green on arm64 (gh-52875511575); red proofs gh-52875481281, gh-52880553212 and one more running
- 2026-12-31T02:18Z Stage 1 ready for review on kit/t1672-pointer-lock; red proofs done (gh-52882864568, gh-52884063319). Left: the two lines for os/tests/offered-globals, the line on the screen, a real game, mouse and screen
- 2026-12-31T02:20Z Stage 1, a game may hold the pointer: handed in on kit/t1672-pointer-lock (df96b15bf3) and read by the coordinator
  - green on both processors: its own check, the neighbours, unit tests and clippy; each rule was seen to fail with it taken out
  - it is offered to every app, so it is read by two outside reviewers before it goes in. Aimed at Build 84
  - not tried: a real game, a real mouse, a game made for X11
  - next, stage 2: a line on the screen the first time an app holds the pointer, that says how to get out
- 2026-12-31T02:27Z Both readings of stage 1 are done, and their points are being repaired, each with its own check
  - most are about order: what ends a hold, when a press stops counting, and where the pointer stands afterwards
  - it goes in after the repairs are read again. Still aimed at Build 84
- 2026-12-31T03:26Z Follow-up on the held pointer: more checks and repairs on kit/t1672-pointer-lock (f8f9bf5e1f); step green on arm64 (gh-52892822573); clippy, tests and neighbours on both processors running
- 2026-12-31T03:49Z Held pointer, head f8f9bf5e1f on kit/t1672-pointer-lock, pushed. Follow-up points repaired and checked.
  - Green at this head: clippy, 811 tests, pointer_hold and neighbour steps, arm64 gh-52893795599, x86_64 gh-52893810093.
  - Left: coordinator's read and one more outside look; the two offered-globals lines; the line on the screen; the offer of a constraint in the text picker; a real game, mouse, touchpad and screen.
- 2026-12-31T03:52Z Head 6cf2138244 (pushed): a banner that comes, changes or goes over a held pointer leaves the hold; the pointer goes through it, locked or confined. Other pieces of the desktop's end it as before. One check each; the page has the rule. Runs on both processors and one without the change are going.
- 2026-12-31T04:16Z Head 6cf2138244: runs passed on arm64 (gh-52897025555) and x86_64 (gh-52897036570): lint clean, 811 tests, the chosen steps 0 failed. Without the change the two banner checks fail (gh-52897047084). Left: as in the entry before on the banner's rule, plus a game through Xwayland to try on the test PC.
- 2026-12-31T04:18Z Read by the coordinator from df96b15bf3 to 6cf2138244: the banner rule is as asked, and only the desktop's own banner is gone through. One early return could have left the hold waiting (not reachable today): closed in 81c798415c. A last outside look is under way; then it joins the 84th build and gets the whole desktop run
- 2026-12-31T04:24Z The last outside look is judged. One repair from it: a confined pointer slides from where it met the edge of its region (0bb35af682), with a check. Runs: gh-52900976004 (arm64), gh-52901010954 (x86_64)
- 2026-12-31T04:37Z Both runs of the last repair are green (gh-52900976004 arm64, gh-52901010954 x86_64). Joined in kit/joint-84 (the 84th build) at a447306d9e; the whole desktop run follows with the last joins. Left after it: the line on screen the first time a game holds the pointer (a design round), and a real game with a mouse and a touchpad
- 2026-12-31T04:38Z One more piece: after the menu bar's key and Escape, the game has its hold back with no new press, as the owner approved in T1639's preview. At work
- 2026-12-31T04:40Z Head 58f662f427 (kit/joint-84 merged in): after the menu bar's key and straight back, the window's press counts again. Runs on both processors and one with the guards removed are going.
- 2026-12-31T05:11Z Head b9c855f483: runs passed on arm64 (gh-52905284853) and x86_64 (gh-52905313281): lint clean, 811 tests, the pointer, menu and swipe steps 0 failed. The checks of the menu visit fail with each guard removed (gh-52904917723).
- 2026-12-31T05:11Z Joined in kit/joint-84 (the 84th build): the hold comes back after the menu's key and straight back. Green on both processors (gh-52905284853 arm64, gh-52905313281 x86_64), each guard seen red without it (gh-52904917723)
- 2026-12-31T05:32Z The 84th build's whole desktop run (52907615849) was red on both processors, for two faults of its checks, both of this task's.
  - The check's own table of what each program is offered lacked the two new names, and the program that plays the game was not handed to the machines that run the checks. So the steps for the hold and for the bar over full screen ended early and judged nothing.
  - Both repaired at 946113236c. A new whole run is going: 52909210477.
- 2026-12-31T05:47Z The whole desktop run 52909210477 is green but for one check with the graphics renderer, on both processors: a menu forgets the press, with nothing held.
  - What it looks like: the check opens its menu before the press has reached the program, so the menu is refused and nothing is forgotten. The check now waits for the press and says when a menu is refused (97ae18e16f).
  - Being proven with and without the repair, twenty times each: gh-52910898145 (arm64), gh-52910917447 (x86_64).
- 2026-12-31T05:52Z The first two proof jobs proved nothing: the compositor did not compile there, a system library was missing. Started again with it: gh-52911535171 (arm64), gh-52911547533 (x86_64). The whole desktop run at the same commit: 52911558414.
- 2026-12-31T06:02Z Proven: with the repaired check all 20 rounds pass on arm64 and on x86_64; without it 9 and 11 of 20 fail, each time because the menu was refused (gh-52911535171, gh-52911547533).
  - Both jobs say "failed": the script counted the old rounds among the new ones. The result files show the split. The compositor needs no change.
- 2026-12-31T06:13Z The whole desktop run at the repaired commit is green on both processors (52911558414, part 8 on its second try for T2874).
