---
id: T808
title: Framework: several desktop surfaces in one program
status: queued
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T21:07Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

Today a process shows one desktop surface: a second <ShellSurface> is warned of and not shown. One program for the bar, the dock, the notifications, the overlays and the launcher needs several at once, each with its own place, size, layer and screen.

What must hold: a script error in one surface leaves the others standing, a surface that is not shown costs next to nothing, and the menus and keyboard focus of each work as they do today.

## Done when

- [x] Two and five surfaces in one process, opened and closed at run time, each with its own layer, size and input, checked under our compositor
- [x] An error thrown in one surface's tree takes down that surface only, and it comes back
- [ ] The memory of one, two, three and five surfaces in one process measured beside one process each, on the software path and, by the base system's coordinator, on the test PC's GPU
- [x] kit/docs/shell-surfaces.md says it, and changes.md has its entry

## Log

- 2026-12-23T12:38Z A first shape of the interface sent to T809's agent and the coordinator, from reading only; the work starts after T668 and T762.
  - Any number of <ShellSurface> in a program, and a new <Part name> around each part of the desktop, where an error stops and from which the part is mounted again.
  - Each surface with a tree and frames of its own in the backend; React stays one root.
  - Found: an error thrown in an event handler, a timer or a promise ends the app's whole JavaScript thread today, so a boundary alone is not enough.
  - First step when it starts: the memory of 1, 2, 3 and 5 surfaces in one process.
- 2026-12-23T12:39Z The coordinator's answers on the first shape (#5810):
  - <Part> is where an error stops: yes.
  - The framework installs the handler for errors in timers and promises when a program uses <Part>, and its line names the part when it is known.
  - A part that fails over and over stays down after a few tries, with one line saying so; the others go on. The compositor's own start limit stays for the whole program.
  - A display given by name is part of this task.
  - The memory of 1, 2, 3 and 5 surfaces in one process is measured and sent before the rest is built.
- 2026-12-23T12:41Z Correction to my first entry: an error in an event handler is caught and logged today (T809's agent, and seen in reconciler.ts). Timers, promises and async handlers do end the app's thread.
  - Proposed split with T809, if the coordinator agrees: T809 writes <Part>, its tries, the handler and the exit when the thread ends. This task does the surfaces.
  - Accepted from T809's design (kit/docs/proposals/desktop-program.md on its branch): a surface is known by its name, so one removed and mounted again in one update stays on screen; a second one of the same name is not shown, with a line.
- 2026-12-23T12:55Z The memory job is written, not sent: 1, 2, 3 and 5 surfaces in one process, beside one process each, on both painters; then five with four removed.
  - It uses a trial of several surfaces that has never been compiled. It goes after T668's and T762's jobs.
- 2026-12-23T13:59Z The memory job is in the line (20261223-135909-1a90).
- 2026-12-23T14:51Z On it again. The memory job has passed (20261223-135909-1a90), but its figures are not reported yet: it does not show that every surface was on the screen.
  - Its two painter columns are one and the same: on Linux a desktop surface is always drawn by the GPU path, which is software in that container.
  - A second, shorter job looks at the display itself, and runs the parts as separate programs at the same time.
- 2026-12-23T15:04Z The design is written while the memory job waits, and nothing is built: one tree with several roots, and what a window will need that a surface does not. It is committed on the task's branch, not pushed: section 1, the memory, is still empty.
  - The second memory job failed at its first reading, a fault of the script. It is corrected and sent again: 20261223-150114-a036, 13th in the line at 15:06Z.
- 2026-12-23T15:05Z The coordinator's rulings (#6581):
  - A changed `name`, or a `keyboard` going to or from `onPress`, replaces the surface right away: closed and made again in one commit, its content kept in the tree. It goes into the docs and gets a check.
  - `useDisplayScale` for each surface belongs to this task.
  - Both are in the design. The coordinator reads it once the memory numbers are in.
- 2026-12-23T15:30Z The memory is measured (job 20261223-150114-a036, passed), and the design has it: kit/t808-surfaces at 8d7475c22, section 1.
  - Five surfaces in one program take 276 MB; as five programs, 826 MB (proportional set size, median of 3 runs).
  - One, two, three and five surfaces: 245, 246, 257 and 276 MB in one program; 243, 384, 526 and 826 MB as programs of their own.
  - A further surface costs about 8 MB in the same program, about 146 MB as its own.
  - Four taken away give back 4 MB hidden and 7 MB closed, of the 31 MB they had added.
  - Measured on the build machine with software drawing and small surfaces, each surface seen on the display before each reading. The graphics card on the test PC is still to be measured.
  - Nothing is built. Waiting for the kit coordinator to read the design before step 1.
- 2026-12-23T15:31Z The coordinator has read the design and approved it at 8d7475c22 (#6764). Step 1 starts: the tree shared, with one surface as today, on top of the renderer pin's branch (c6e9280d2).
  - An unmounted surface stays hidden under its name, as today; step 2 measures it and may change it.
  - Two additions to the design: a window's node is a root of the shared tree from the start, and step 2 measures how long one part's update holds up another's animation.
- 2026-12-23T15:39Z Step 1 is written: kit/t808-surfaces at 159151f38, on the renderer pin's branch. It is not compiled or checked yet.
  - The tree is in the program once, and the state of each surface or window reads it. A batch is applied in one place, and what it asks for (focus, scrolling, a field's text) is a step of its own, done by the root's state.
  - The core has a window node, a root as a shell surface is. No app sends one yet.
  - The design has the check of a part that holds up the others: the lock screen and the launcher, in one program and in two.
  - The build machine refused the job for lack of disk space. The kit coordinator is asked for a hosted run of the whole suite.
- 2026-12-23T15:43Z The whole kit suite runs on 159151f38, both architectures and macOS: run 51372101789, started 15:42Z by the coordinator.
  - The backend crate's own tests, two of them new, run as a hosted job once that tool is on main and in this branch. The branch is not pushed to while its run is going.
- 2026-12-23T15:55Z The suite's run on 159151f38 (51372101789) stopped at the compile, with one error: the state now holds a counted reference, and the closure that hands it to the surface's overlay took the field out of the wrapper that says it stays on its thread. No check ran.
  - Corrected in f0d480432, with main merged. A hosted job compiles it and runs the core's and the backend crate's own tests (gh-51374894260); the whole suite is asked for again when that passes.
- 2026-12-23T16:00Z f0d480432 compiles, and the crates' own tests pass on arm64 (hosted job gh-51374894260): the backend's 35 and the core's 18 tree tests, the new ones among them.
  - The whole kit suite is started on it, both architectures and macOS. Nothing is pushed to the branch until it ends.
- 2026-12-23T17:01Z The whole kit suite passes on step 1, f0d480432 (run 51375800981): arm64, x86_64 and macOS, no FAIL.
  - On x86_64 the parts under our own compositor were not judged, as no compositor is built for that half; they passed on arm64. Four launch cases are judged on neither, since the runner allows no user namespace, and macOS leaves out two display-scale checks.
  - Tonight's batch on main is merged: f1d687e2b, pushed. Three files conflicted, and two places in main's new code read the tree the old way and are converted. A hosted job compiles that head and runs the crates' own tests (gh-51388790652).
- 2026-12-23T17:05Z The merged head f1d687e2b compiles and the crates' own tests pass (hosted job gh-51388790652, arm64: the backend's 44, the core's 18 tree tests). It is given to the coordinator for the joint tree.
  - Step 2 (several surfaces) begins: T809, which it waited for, is on main.
- 2026-12-23T17:06Z Step 1 does not go in tree A: four pieces that landed beside it read the state's own tree. Its branch takes tree A (6aef276f4), converts them, and is given again for tree B.
- 2026-12-23T17:08Z Tree A is merged (e50fc6061). Converted to the program's one tree: where a field's caret is told and drawn, the text put at a caret, the question about cut text, the box a multi-line field scrolls in, the reach of a scroll fade, and the dialog that scrolls to its first field. The followed sizes and the work under way read no tree.
  - Hosted job gh-51390346609 compiles it and runs the crates' tests and those pieces' checks, with the surfaces' own.
- 2026-12-23T17:11Z Hosted job gh-51390346609 stopped at the compile, on two faults of tree A itself (a field missing in host.rs, an event's new form in the launches' test). Told to the coordinator, repaired the same way here, and the job runs again.
- 2026-12-23T17:21Z Step 1 with the landing tree merged (b4f189bbf), a hosted job on arm64: the crates' tests pass, and of the pieces' own checks 203 pass and one fails, lifetime.sway.line.sandboxed.
  - The failure is laid to the job, not yet shown: it built the native module without the checks' hooks, which that check needs to stand an app in a sandbox.
  - The job runs again with the hooks, on fcddb2bab, which has the landing tree's repair merged too (the same two edits, no other change).
  - The parts under our compositor were not judged: a hosted job has none.
  - Step 2 is being written: the core says which roots a batch changed and where each of its effects goes; nothing of it is compiled yet.
- 2026-12-23T17:31Z Step 1 on tree A (fcddb2bab): the hosted run passed, 204 checks, 0 failed.
  - The one failure of the run before (lifetime, the line in a sandbox) was the job's own: it built the native module without the checks' hooks.
  - Not judged there: 5 cases that need our compositor. x86_64 and macOS were not run on this head; the joint run covers them.
  - Step 2 (a surface for each, by name) is written, with its check (part several-surfaces); not compiled yet.
- 2026-12-23T17:32Z Step 2 pushed (655690a89), not compiled before: its first hosted run builds it, runs the crates' tests and 25 behaviour parts, the new several-surfaces among them.
  - A surface goes to the display it names; one that is not there gives the main display and a line, and the surface goes to it once it is.
- 2026-12-23T17:49Z Step 2 compiles and works on its first hosted run (655690a89, arm64): the crates' tests pass; 25 behaviour parts, 480 checks passed, 8 failed, all 8 in the new several-surfaces part.
  - 5 of the 8 were faults of the new check (a place 28 points off, a key the field takes itself, a second display that moved the first).
  - 1 is a fault that is on main too: in a shell surface, an element with no motion of its own fades in and out over 0.3 s, where in a window it appears at once. The renderer's setting for it was never given to surfaces. Fixed on the branch.
  - 1 is open: when one surface comes or goes, the others draw 4 frames; they should draw none. A diagnosis runs now.
  - 1 follows from the others.
  - First number for one part holding up another: while a panel of 600 boxes is redrawn, the longest wait between two frames of the bar's animation is 23 ms, against 17 ms at rest.
- 2026-12-23T18:02Z Step 2, the second hosted run (gh-51398873122, arm64): 78 PASS, 4 FAIL, all in the new part.
  - Two were the check's own (a key we do not name).
  - One is a fault of ours, repaired in 322ef903d: a surface whose display goes away was hidden and its app never told (onClose).
  - One is being explained: the surfaces that stay draw a frame when another comes or goes under sway.
  - First readings of the bar's longest wait on the software path, in one program and in two: 23 and 18 ms as the launcher opens, 111 and 26 ms as a key changes its rows, 155 and 26 ms as the lock screen comes up. So the aim (no missed frame) is not met there.
  - A surface hidden and shown again is on the screen after 40 ms, one closed and made again after 33 ms.
  - The fade of a surface's elements is on a branch of its own, kit/t808-surface-motion (d75be8fdd), being checked.
- 2026-12-23T18:18Z The fade of a surface's elements: kit/t808-surface-motion at be836864f, checked with the line and without it (gh-51402709961, arm64); told to the coordinator for its next tree.
- 2026-12-23T18:19Z Step 2 at 322ef903d (gh-51401595997, arm64): 13 parts, 326 PASS, 0 FAIL, 5 UNJUDGED (they need our compositor); the backend crate's tests pass.
  - The frames of the surfaces that stay are explained: sway tells every surface its size again when one comes, goes or changes size, and each answers with a frame, one for one. Nothing of them is built again, and a change that keeps a surface's size draws in that surface alone. Under our compositor the check asks for no frame at all; that has not run yet.
  - The bar's wait while the launcher or the lock screen draws is the painting by the processor (up to 641, 119 and 153 ms of encoding). What they do on the thread before that is 1.0, 1.4 and 6.1 ms at most, so the check holds that under one frame; the waits with a graphics card are for the test PC.
  - Next, 74bb82dc3: a surface that is unmounted is closed, as the design asks when that is as quick (33 ms against 40). Its checks, its come-back time and the memory are in a run (gh-51404980722).
- 2026-12-23T18:27Z Step 2 is merged with the joint tree k2 (f955ab236, not pushed yet: two hosted jobs of the head before are still going).
  - Menus out of a shell surface (T879) were kept once for the program; each surface has its own now.
  - Found on the way: with a menu open out of the bar, a press on another surface of the same program goes to that surface and leaves the menu open, since the display server ends a menu only for another program's press. Every surface now catches that press. shell-menus has a second surface and three more cases for it.
- 2026-12-23T18:36Z Step 2 before the merge with k2 (74bb82dc3) is green on arm64: 561 PASS, 0 FAIL, 0 UNJUDGED under our compositor (gh-51405107778), 152 PASS, 0 FAIL on sway (gh-51404980722).
  - The four frames of the surfaces that stay are sway's: it sends each a new configuration at the same size. Under our compositor they draw none.
  - A surface that is unmounted is closed now, not hidden: it comes back as fast (a panel 37 ms against 40, a dock 36 against 40).
  - The merged head a2cc33a06 is pushed; three hosted jobs run on it: gh-51408632911 (the crates' tests, sway), gh-51408649568 (our compositor, with menus out of two surfaces), gh-51408667065 (memory).
- 2026-12-23T18:51Z The merged head a2cc33a06 under our compositor (gh-51408649568, arm64): every part green but one new check, shell-menus.second.
  - Menus out of a second surface open, pick and close, and a press on either surface closes a menu open out of the other. What failed is a distance: out of a surface at the bottom of the screen the menu covered its title by 2 points instead of standing 2 off it. The gap goes to the display server as an offset where the title fills its surface, and an offset is not turned round when the menu is turned to open above. Such a menu now asks to open above from the start.
  - The work is one commit on tree D's base now, branch kit/d-surfaces, not pushed until the job on sway (gh-51408632911) is read.
- 2026-12-23T18:55Z The merged head a2cc33a06 on sway is green (gh-51408632911, arm64): 423 PASS, 0 FAIL, 3 UNJUDGED that need our compositor; 276 of the core's tests and 45 of the backend's.
  - Step 2 is pushed as one commit on tree D's base: kit/d-surfaces, 602255a1e. Its one hosted job runs: gh-51412303931 (compiled, the crates' tests, our compositor and the surfaces' parts).
- 2026-12-23T19:12Z kit/d-surfaces (602255a1e, on base-d2) is green on arm64, gh-51412303931: 323 PASS, 0 FAIL, 0 UNJUDGED, under our compositor and sway, with the crates' tests. The menu above a dock stands 2 points off its title now.
  - On tree D's newer base it is kit/d-surfaces-2, d65f13097, one commit on base-d3. New there: a menu's items are in the inspect tree under its title in the surface they opened from, and an action on one looks only in the surface it names (T535's readers with several surfaces); a frame asked of a program with no surface is answered at once.
  - Its one hosted job runs: gh-51415877020.
- 2026-12-23T19:26Z Step 2 is ready to merge: `kit/d-surfaces-2` at db2a35e17, on `kit/base-d3`.
  - Job gh-51415877020 ran on d65f13097 (arm64, sway and our compositor): 199 PASS, 0 FAIL, 0 UNJUDGED in shell-menus, several-surfaces, overlay-surfaces, first-size and kept-size; the core's and the backend's tests passed.
  - The commit after it changes one sentence of the design and was not run.
  - Memory of 80 surfaces that came and went: 248.3 MB before, 250.6 after 40, 249.4 after 80, so a cost paid once and not a leak.
  - Not run: x86_64 and macOS (the joint tree's full run). Still open: step 5, the memory and the bar's waits on a graphics card.
- 2026-12-23T20:09Z The second step is on main in f788a470b: several surfaces in one program, each with its own layer, size, keyboard and menus. Left: the bar and the launcher in one program only after a measure on the test PC's card.
- 2026-12-23T20:14Z The launcher's own check (T972, gh-51424549417, one run, arm64, drawn by the processor) answers when its first drawing falls: at the start of the session, no more than 5 ms from the bar's own first appearance.
  - So the 661 ms the bar waited as the launcher first opened is no longer met at a key press in that design: from the key to the screen is 26 ms at the median, 31 at the most, of 20.
  - Still to be read in one program, on the test PC's card (step 5): the launcher's first drawing now falls where the bar appears.
- 2026-12-23T20:40Z checked: Two and five surfaces in one process, opened and closed at run time, each with its own layer, size and input, checked under our compositor
- 2026-12-23T20:40Z checked: An error thrown in one surface's tree takes down that surface only, and it comes back
- 2026-12-23T20:40Z checked: kit/docs/shell-surfaces.md says it, and changes.md has its entry
- 2026-12-23T20:40Z The joint tree's run read on both architectures (51420238207 at 87ea5bb0b): 0 FAIL in every part of this task, and the desktop's run 51420244117 is green.
  - Items 1, 2 and 4 ticked by it. Under our compositor on arm64: several.ours (two, five, two again; a change in one draws nothing in the others), shell-menus (27 lines: a menu, a press and the keyboard of a bar and a dock), program (a part that throws is left out while the bar stays; the bar comes back). x86_64 has no compositor in the workflow, so there the same runs on sway: 18 and 5 lines, 0 FAIL.
  - Memory, x86_64 on the software path: two surfaces 185 MB, five 195, two again 185; after 40 and 80 more had come and gone 189 and 190.
  - Item 3 stays open for its second half, the test PC's card, with the bar's waits.
  - One reading is worse than before: a key in the stand-in launcher held the bar once for 424 ms on arm64 and 332 on x86_64. The five earlier readings said 87 to 128, all on trees from before the renderer moved (907790f88). Nearly all of it is the launcher's painting by the processor. It is read again alone next.
- 2026-12-23T20:40Z Correction to the last entry: the five earlier readings of a key in the launcher (87 to 128 ms) were not all from before the renderer moved. The fifth, 121 ms in gh-51412303931 at 602255a1e, already had the renderer of today.
  - So the renderer's move does not explain the 424 and 332 ms. What differs is that these two were read in a full run, after 20 other parts, and the five each in a job of their own. The cause is not known.
- 2026-12-23T20:41Z Second correction, counted this time: the full run had 17 parts before this one, and the five earlier jobs had 6 to 17, so 'in a job of their own' was wrong and the order explains nothing either.
  - What is left as a difference is the code between 602255a1e and 87ea5bb0b, or how the full run's machines are set up. The same check runs next at today's main in a hosted job: a reading near 120 ms there points at the machine, one over 300 at the code.
- 2026-12-23T20:49Z The key in the stand-in launcher, read again (gh-51433678435, arm64, one machine, three readings in a row, at bd55fcd4f): the bar held once 442.4 ms, then 49.8, then 49.1. Of the 442.4 ms, 431.5 are the launcher's own encoding of a frame.
  - As it opens: 669.0 ms, then 100.4 and 101.0. The lock screen: 225.5, then 91.8 and 86.8. In programs of their own the bar's longest was 20.3, 25.0 and 28.3 ms in the first reading.
  - So the long time is the first reading's on a machine, and the code did not make it slower. What I take to be the cause, not proven yet: the drawing programs are compiled the first time and kept on the disk after that. A job that reads it with that folder empty and then kept is under way.
- 2026-12-23T21:06Z The slow first opening is proven to be the drawing programs, compiled once and then kept on the disk (gh-51434920010, arm64, software drawing; the cache folder emptied and kept, twice each).
  - Launcher's first frame: 674 and 674 ms to draw with it empty, 99 and 100 kept. The bar's longest wait at the first key: 438 and 425 ms, against 57 and 51. As the lock screen comes up: 227 and 170 ms, against 90 and 92.
  - From the code, not seen on the image: they are under XDG_CACHE_HOME, so a person meets it in a new account's first session and after an update that brings another driver or renderer, not after every update. Not read on a graphics card.
- 2026-12-23T21:07Z The slow first opening is a task of its own, T1046, after step 5 here. The two folders' places are in the page's section 6, the renderer's marked as read in the code only.
