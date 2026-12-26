---
id: T1566
title: Render stack: 120 a second with room to spare, on an M1 and with a 5K screen (the desktop's and the framework's layers)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T17:20Z
---

## Goal

The owner, 2026-12-25, to the Mac coordinator, who passed it on: "Let's make sure we have an agent working on optimizing every layer of the render stack. Our goal is consistent 120hz, with headroom, even on something like M1, even with a 5k display attached. We're not aiming for macOS level performance, we're aiming to smoke it out the water."

This task holds the framework's and the desktop's layers together. T1565 has the Apple layers (the graphics card's driver, the screen's, the kernel). T274 has the system's (who gets the processor, the disk and the memory).

The layers here, each with an agent of its own:

- The blur, made again in every frame: T1563.
- The compositor's frame without any blur: what it draws, how much of it nobody sees, and when the screen could show an app's picture with no drawing of ours at all.
- An app's own frame, from the change in React to the picture handed over.
- Several screens: today the desktop draws only one, so a 5K screen beside the laptop's own shows nothing. That is T985, and it no longer waits for the clipboard's two tasks.

The rule for all of them: first a reading, then a list by what each change saves, then one change at a time with its reading before and after.

The number for the room is the coordinator's proposal: under half of a refresh, 4.2 ms, for the desktop's own part. The first readings may move it, and the reason is then written here.

## Done when

- [ ] Each layer of ours has its cost read apart, on both real machines and at the size of a 5K screen: the compositor's frame without blur, the blur, an app's own frame
- [ ] A ranked list of what to cut, each with its reading and what it saves, agreed with the Mac and the OS coordinators
- [ ] On an M1, at its own screen and with a 5K screen beside it: a drag, a scroll, an animation and a video behind a translucent window each keep 120 pictures a second for a minute, and none is late
- [ ] Room left, by a number fixed before the work: the desktop's own part of a frame stays under half of a refresh at 120 a second, in 99 of 100 frames
- [ ] Checks in the runs hold the counts (steps, pixels, passes) that need no real card, so that a cost cannot grow unseen

## Log

- 2026-12-25T22:44Z The number is agreed with the OS coordinator: the desktop's own part of a frame under 4.2 ms in 99 of 100 frames, processor and card together, waits not counted.
  - Beside it, theirs: from the moment the drawing thread is woken until it runs, at most 0.5 ms in 99 of 100 frames, with every core busy and the disk being written to (T274). Both are targets, not readings.
  - At work since 22:43Z, each with a plan first: T1563, T1567, T1568 and T985's first step.
- 2026-12-25T22:48Z The number is agreed by all three coordinators, for the laptop's own screen and with a 5K screen beside it: under 4.2 ms of the desktop's own time in 99 of 100 frames.
- 2026-12-25T23:19Z First counts of a desktop frame without blur, on a hosted runner (T1567, job 51860773472; test windows, all opaque; no graphics card, so no time of one):
  - In six scenes at 2560x1600 and 5120x2880, nearly every changed pixel is drawn once: 0 to 8 % is drawn twice, 15 % while a window is dragged at 2560x1600 (its shadow and the wallpaper under it).
  - At 5120x2880 with a scale of 1.5, drawing large and shrinking writes about 23 million pixels a frame, against 8 million at the exact scale.
  - So the scene's own drawing holds little to cut. A window with the material round its content is still to be counted.
  - An app's own frame (T1568, job 51861345401) has its first tables too; two of them say a small change draws the whole window, and that is being looked into before anything is concluded.
- 2026-12-26T00:14Z One pack for each of the two real machines is handed to their coordinators: the blur step by step, a frame without blur, and an app's own frame, all from one commit (0bc692fd5), tried whole on a hosted runner of each processor type first.
  - Its readings rank the cuts; they are told by message, not here.
  - Two of the three first cuts are being tried before that, since they change what is drawn and not only how fast: an app tells the desktop only what changed (T1568), and a full-screen app is shown from its own picture (T1567), which works on a runner's virtual card, behind a switch that is off.
- 2026-12-26T00:31Z Two faults of the measuring pack found on a real machine and repaired (dfc14e71f, kit/t1566-headless-card).
  - A compositor without a screen offered apps shared memory only, so an app under it was drawn by the software driver although the machine has a card. It now offers what a session offers, only where a card draws.
  - The timer of a whole pass reached the card with the next frame, so at a paced rate the wait was counted as work.
  - A second pack is made for both kinds of machine and handed over.
- 2026-12-26T00:37Z The three measuring tools are on main, with their pages; kit run 51867236382 and desktop run 51867239540, read job by job. The readings of the two real machines come next and rank the cuts.
- 2026-12-26T01:18Z The readings of the test PC so far are thrown away. The OS coordinator found that the machine ran far below its speed the whole time. Nothing is ranked by them. It is read again now, with a guard that stops when that happens.
- 2026-12-26T01:31Z The next build, `kit/joint-v`, did not compile: the blur's comparison (T1563) read a field at the place it had before the several-screens change (T985). Each branch was green alone; the coordinator put them together without compiling.
  - Repaired in `kit/joint-v2`, laid on main again. A short job compiles it and runs its steps before the whole runs start.
- 2026-12-26T01:48Z The next build (kit/joint-v2) compiles: clippy clean with and without the scanout check, 368 unit tests, the four steps its branches touch 138 lines and none red (gh-51878212434). Its two whole runs are going.
- 2026-12-26T02:18Z On main in ec73c9fc4: the compositor without a screen of its own can draw on a card, so an app's window there is drawn as in a session; kit run 51878237684 and desktop run 51878240395, read job by job.
  - The PC's readings were taken again with its cooling right, and they count. A fault they led to in our own list is filed as T1576.
- 2026-12-26T04:14Z Three more cuts are on main with the twenty-second build: a slow app no longer holds up a frame (T1573), the threads that draw run at once on a busy computer (T1577, T1578), and a blur asks a third less of the driver (T1563).
- 2026-12-26T05:16Z The first of the two real machines was read again, with the blur's savings and the shorter "what changed" in it. In one sentence: the blur's own drawing is no longer what makes a picture late.
  - What is left over the target on the largest screen is mostly not drawing: the computer slows itself down between two pictures. How much of that may be asked for is with the owner (T1186).
  - Two scenes still tell the desktop too much: a video in a window tells the whole window, and a sliding sidebar about half. They are the next cuts on the app's side (T1568's page).
  - The bench's resize scene counts more than 100 %: the window grows while the bench divides by its first size. To be repaired with the next change of the bench.
- 2026-12-26T05:26Z Two more cuts are on main with the twenty-third build: a window tells the desktop only what changed (T1568), and the blur stops one step earlier on the way up (T1563). A React list in a tall window no longer waits for its rows (T1576).
- 2026-12-26T05:28Z The desktop's slowest passes look like a second kind of pass and not like a tail. A short run that keeps each of them whole is asked for on the first machine: which part took the time, what it waited for, and how far apart they come.
- 2026-12-26T05:29Z Correction to 05:16Z: the video and the sidebar are not cuts.
  - The video of that scene fills nearly the whole window, so telling all of it is right. Its slow frames are the first three after each start.
  - The sidebar moves everything beside it, and its frames fit.
  - What is left on the app's side is a fast scroll through a list in a very large window. How much of that is our own part, and not the renderer's, is measured next.
- 2026-12-26T05:44Z The slow passes on the first real machine come by count, at even intervals, and the time is in the graphics library (T1582 looks for the call).
- 2026-12-26T07:13Z The twenty-fourth build is on main: the second step of several screens (T985), so what a second screen costs the first can be read without one (the scene two-screens of frame-cost.py), and the last checks of T1573 and T1578, both done.
- 2026-12-26T08:44Z The twenty-fifth build is on main: the blur's steps without the call that made some passes long (T1582), and a React list's scroll that asks for no row's key (T1581).
- 2026-12-26T12:35Z The twenty-sixth build is on main: a fast core for the app in front (T1586), and blurred windows of different sizes (T1587).
- 2026-12-26T17:19Z A real session was read on one of the two real machines (T1582, now closed). A blur in every picture is well inside a picture's time at 60 a second there, and still over our own number for 120 (half a refresh in 99 of 100).
  - What is over it is one kind of pass: every so many hand-overs to the card the graphics library cleans up, and that pass is longer.
  - So the next cut is the number of hand-overs in a pass, not the work of a step. The figures are with the coordinators.
- 2026-12-26T17:20Z Correction: that the number of hand-overs is what makes the long passes so frequent in a session is worked out from the trial's rule, not counted there. First a build that counts them in a session, by the step that makes them; then the cut.
