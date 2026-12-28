---
id: T2220
title: Lock: the approved moves between the desktop and the lock screen
status: in-progress
owner: t1528-wallpaper
area: kit
created: 2026-12-27
updated: 2026-12-28T19:47Z
parent: T1276
---

## Goal

Step 9 of the design page: the lock screen's own animation, over the real desktop and not a picture of it. The setup ends with the same one (T497, T1945), so it is built once.

It needs the lock program first.

## Done when

- [ ] Locking, waking and unlocking move as in the approved look, over the real desktop
- [ ] Pictures at fixed moments; the times of the frames read on both real machines
- [ ] With Reduce Motion they fade

## Log

- 2026-12-28T19:11Z assigned: t1528-wallpaper
- 2026-12-28T19:11Z started
- 2026-12-28T19:11Z Reading first: the design page's step 9, the approved prototypes, the lock in the compositor and its program. One page goes to the kit coordinator before any code.
  - Branch kit/t2220-lock-moves, from the joint branch of the 65th build. The two neighbors (T2219, T2315) are asked what they still change in the lock.
- 2026-12-28T19:15Z The page before the code is with the kit coordinator: who draws what at each moment, what a late program shows, and ten lines that prove it. Nothing is built.
  - Three points wait for an answer: an order to lock in the middle of an opening, waking with no move but the time's fade, and the sign-in's move as a second step.
- 2026-12-28T19:16Z The kit coordinator took the page, and the work begins (for the 67th build). Settled with it:
  - An order to lock while the screen opens turns the move round from where it is. A sleep, another session or the dark still locks at once.
  - Waking has no move: only the time and the date fade in.
  - Added: what a recording or a picture of the screen gets during a move, screens of unlike scale and one that comes or goes in the middle, and the fade alone where there is no memory for the picture.
  - Order: the blur's time on its own, then the compositor's half, then the program's.
  - Not in this piece, for later: the sign-in's move into the desktop, and a person's own wallpaper on the locked screen (the program has to be given the picture first; it follows T1528).
- 2026-12-28T19:27Z Step 1 written and building: the desktop as one picture, sized and blurred by the compositor's clock (src/lock_move.rs), and a trial that holds the move at five points and reads the card's time (test/blur-trial.py --headless --move).
- 2026-12-28T19:47Z The compositor's half compiles and its 585 unit tests pass (hosted run gh-52370085048). The step lock_moves ran once on both renderers: size, place, fade, times, two screens, captures and a move without memory are as asked.
  - Its other lines were red mostly by the step's own faults (the pointer and the padlock at the point that was read, a tolerance under the filter's own spread). They are changed and run again now: not proven yet.
  - The program's half is written, not run yet: it grows and blurs with the stage and stays whole, the flakes' flight turns round where it is, the time comes in over 0.3 s.
  - The compositor tells it with each state whether there is a move at all (moves: not with reduced motion, nor without a graphics card).
  - Where the screen locks with no move (a sleep, another session), no picture of a move is shown: the cover is, until the program has drawn itself in place. A sleep waits 0.3 s for that at most.
