---
id: T2220
title: Lock: the approved moves between the desktop and the lock screen
status: in-progress
owner: t1528-wallpaper
area: kit
created: 2026-12-27
updated: 2026-12-29T04:31Z
parent: T1276
---

## Goal

Step 9 of the design page: the lock screen's own animation, over the real desktop and not a picture of it. The setup ends with the same one (T497, T1945), so it is built once.

It needs the lock program first.

## Done when

- [x] Locking, waking and unlocking move as in the approved look, over the real desktop
- [ ] Pictures at fixed moments; the times of the frames read on both real machines
- [x] With Reduce Motion they fade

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
- 2026-12-28T20:26Z Compositor's half: the step lock_moves is green on both renderers (gh-52371955678: 46 lines with a graphics card's renderer, 45 without). Faults 1 to 6 put back were each caught by the line named before (gh-52373968084).
  - The program's half moves as it ships (apps/lock/test/moves.py, gh-52376911279: 13 lines green; the 14th was red by the check's own limit, changed and running again).
  - The gold with the move was drawn on a Mac's graphics card, since the hosted Linux machines draw it plain: 23 canvas entries without an error, two of them new (half way, and as the next lock begins).
  - The 65th's tree is merged into the branch, with no conflict.
  - Running: the other faults and the wide run.
- 2026-12-28T20:35Z The wide run (gh-52374016448: clippy, the plain build, 585 unit tests, 41 steps): 2429 lines green, 5 red.
  - Two of the five were a fault of mine: without a graphics card the program has no move, so its picture at rest is in its place already. It was thrown away all the same, and dark screens waited 2 s. It is kept now.
  - On the way a second one was found: where the cover was shown already, no frame said that it may stay, so with a program that does not answer the screens went dark 2 s late and a sleep was not let go within a second. Repaired, with a check of its own.
  - The other three were checks that did not know the new word or the opening's new look.
  - Faults 8 to 14 were caught. 7, 15 and 16 were not: the check could not see them. It is changed, and runs again with them (gh-52380383782).
- 2026-12-28T21:04Z The program's half is proven at b74c418a4b (gh-52382662315): the parts lock-moves (14 lines), lock (21), between (11) and sign-in (32) are green, and each of its 8 faults was caught.
  - The two repairs of the compositor are green too (gh-52380383782): with a program that does not answer a sleep is let go after 0.30 s.
  - The design page says what the moves are on the desktop itself. Left to read: the last faults and the wide run.
- 2026-12-28T21:28Z Both halves are proven on arm64 (told to the coordinator, #17253). The wide run at b74c418a4b is green: 43 steps, 2665 lines, 585 unit tests, clippy and the plain build (gh-52382679804).
  - 27 faults were put back and each was caught (the last ones: gh-52382642610).
  - Open: the blur's time and the frames' times on both real machines, x86_64, the whole workflows, and the merge of the 66th.
  - Running: one more line for reduced motion, with its fault.
- 2026-12-28T21:32Z The 66th's joint tree (dbd8ac108b) is merged into the branch, at 254b45ae5e: the bar, the menu and what is started from the locked screen stay as they are, and `moves` is one word beside them.
  - Checks of the merged tree run: the lock's steps (gh-52389901464), the program's parts and tests (gh-52389916749), and the pack that reads the blur's time on a card (gh-52389934325).
  - Next: the prompt for the two outside reviews, then a whole desktop run and a whole kit run.
- 2026-12-28T21:35Z With reduced motion the program is told of no move: checked by its own line now, and red with the fault put back (gh-52389290838, at 3da1fce3dd: 95 lines green on both renderers, fault 23 caught by that line).
  - That makes 28 faults, each caught by the line named for it beforehand.
- 2026-12-28T21:46Z Both outside readings are received and with the author. It goes in when each point is judged and the runs are green.
- 2026-12-28T22:01Z Merged with main (dbd8ac108b), and green there on arm64: the compositor's lint, 624 unit tests and 23 steps of the lock (gh-52389901464), the kit's parts lock-moves, lock, between, sign-in and lock-screen on both renderers (gh-52389916749), and a pack that measures a move's frames on a real card (gh-52389934325). Both outside readings received, judged; the repairs are in c0782ae82a and 874af1e995, their runs are under way.
  - 35d16fc671: the cover is weaker under the program's picture only where the surface says that nothing is seen through it; `isOpaque` of a <ShellSurface> says so, and the locked screen sets it. Its runs: gh-52394644649, gh-52394668284, gh-52394684579.
- 2026-12-28T22:24Z ce10dea019: the cover's guard and `isOpaque` with their checks, on arm64: the compositor's lint and 624 unit tests, 15 steps of the lock on both renderers, the kit's parts lock-moves, lock, lock-screen and shell (gh-52394644649, gh-52394668284, gh-52396846847).
  - Of the faults put back all were caught but two, whose check ended before it could say so. The check is repaired and runs again (gh-52398619689).
  - The whole kit run and the whole desktop run of the branch are started.
- 2026-12-28T22:36Z gh-52398619689 at ce10dea019: `lock_moves` 109 PASS on both renderers, and the last two faults are caught, so all of them now are.
  - With `isOpaque` a whole frame of the locked screen at rest, 3840x2160, takes 46.5 ms and not 67.3 on a hosted machine's software painter.
- 2026-12-28T23:07Z The whole runs of ce10dea019 (kit 52398624350, desktop 52398628551) are read. Two red lines were this piece's, both in checks: two motions were not on the list of those that are not the standard's, and a check of the blur took a lock that comes as one opens to be whole at once. Repaired in 9e62450dc3.
  - Not this piece's: the reader's bus and the network question's paste in shard 6, repaired with the 66th, and one part whose checkout ran out of time.
  - The branch has the 67th's joint tree in it now (eb57e0eccd), and both whole runs go again on that.
- 2026-12-28T23:14Z Read whole by the coordinator and joined to the 68th's tree (kit/joint-68). Its own runs' last lines and the faults' table are still to come.
- 2026-12-28T23:25Z gh-52405236638 on the merged tree (eb57e0eccd, arm64) passed: lint, 638 unit tests, nine steps of the lock and of the moving blur with 455 PASS lines and none red, and the last fault caught. With it every fault that was put back was caught at the line named for it.
  - The piece is in the 68th's tree (kit/joint-68). Both whole runs of the branch are still going.
- 2026-12-28T23:48Z checked: Locking, waking and unlocking move as in the approved look, over the real desktop
- 2026-12-28T23:48Z checked: With Reduce Motion they fade
- 2026-12-28T23:48Z The whole runs of eb57e0eccd are read. Desktop 52405246391: green, 8 of 8 parts on arm64 and on x86_64. Kit 52405241384: all of arm64 and macOS green but one line that is not this piece's, the window's report in `unit` (T2393), repaired in the 68th's tree. For that line the kit's x86_64 jobs did not run on this branch.
  - Ticked with them: the moves over the real desktop, and the fades with Reduce Motion. Both outside readings received, judged.
  - Open: the times of the frames on both real machines. The pack for that is with the OS coordinator.
- 2026-12-29T01:22Z One line of the step desktop_corners was red once in the joint run 52421230149 (OpenGL at 1, arm64): after the lock opens the bar lay a fifth of a pixel too low.
  - By reading: the picture a check gets is the last frame's, and the lock is open by the clock, up to a frame earlier. The red picture fits the move 845 ms into its 1000, so that frame took about 150 ms on that runner.
  - The check waits now for the first frame without the lock, and so does window_pictures, which looked at the same moment (kit/t2220-corners). A trial that holds the moment, and two faults, are running.
- 2026-12-29T01:35Z gh-52424613721 ended red, by my trial alone: it asked for the lock in a way this start does not take. The rest of it is as meant.
  - desktop_corners, window_pictures and lock_moves pass on both renderers with the new wait. With the corners left out after a lock, and with a rest of the lock left after it opened, the line after the opening is red.
  - The trial runs again, repaired (gh-52426291319).
- 2026-12-29T01:43Z The trial shows it (gh-52426291319): with slow frames a picture taken at the moment of "open" is the move's last frame with OpenGL, in 26 of 40 openings. After the next frame it was the desktop at rest in all 80, on both renderers.
  - So nothing was wrong with the move, only with the moment the check looked. kit/t2220-corners (8c9553710c) is handed in.
- 2026-12-29T02:54Z What the softening of the lock's moves costs was read on a real graphics card, a fast one, in the whole form: nothing red, and nothing that a person could notice. A small card is still to be read, on the laptop.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
