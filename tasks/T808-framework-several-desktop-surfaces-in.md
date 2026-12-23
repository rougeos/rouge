---
id: T808
title: Framework: several desktop surfaces in one program
status: queued
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T17:11Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

Today a process shows one desktop surface: a second <ShellSurface> is warned of and not shown. One program for the bar, the dock, the notifications, the overlays and the launcher needs several at once, each with its own place, size, layer and screen.

What must hold: a script error in one surface leaves the others standing, a surface that is not shown costs next to nothing, and the menus and keyboard focus of each work as they do today.

## Done when

- [ ] Two and five surfaces in one process, opened and closed at run time, each with its own layer, size and input, checked under our compositor
- [ ] An error thrown in one surface's tree takes down that surface only, and it comes back
- [ ] The memory of one, two, three and five surfaces in one process measured beside one process each, on the software path and, by the base system's coordinator, on the test PC's GPU
- [ ] kit/docs/shell-surfaces.md says it, and changes.md has its entry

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
