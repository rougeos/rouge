---
id: T109
title: The desktop always takes priority: no app can crash, stall or take over the shell (D86)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-18
updated: 2026-12-30T05:33Z
---

## Goal

D86 (owner, 2026-12-17): "It's all about predictability. A single app should never be able to crash or take over the DE. The DE itself always takes priority."

This task is the part built in the compositor, the shell and the framework. The principle and the base system's part are the OS coordinator's (T114; specs/32-guarantees-base-system.md, section 2).

What holds today:
- a window whose app does not answer is marked and darkened;
- checks flood the compositor with titles, popups, shapes and materials.

What is missing:
- a limit on what one client may hold in the compositor;
- Force Quit;
- the dialog when memory runs out: apps are paused and the user chooses what to quit (D173). It must be drawn with apps frozen and no memory to spare;
- the compositor's heartbeat to the base system's watchdog (D173): today it only reports that it is ready;
- one deliberately hostile app that tries everything.

Each guarantee ends as a check that tries to break it.

## Done when

- [x] The desktop's share of Q201 is written beside the base system's (specs/32-guarantees-base-system.md, section 2.4): each way an app could crash, stall or take over the compositor or the shell, with what holds against it.
- [x] A check for each guarantee, run against a deliberately hostile app (spinning, leaking, flooding, grabbing, never answering).
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator."
  - The principle, its open question and the design put to the owner go to the OS coordinator (T114).
  - This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, 2026-12-18): a desktop that stops answering is ended and restarted automatically after a deadline (the owner: "It is paramount that we build the desktop in a way that this doesn't happen"): the base system runs the watchdog and the compositor answers a heartbeat;
  - the deadline and whether apps survive the restart are open. Out of memory: "We pause apps and open a dialog to ask the user what to kill, like on macOS."
  - The dialog is the desktop's and must be drawable with apps frozen and no memory to spare; the base system pauses apps and keeps memory aside for the session.
- 2026-12-18T05:45Z From the OS coordinator, for the session's units (memory layout on main since 03caf727, spec 32 section 2.2.1 and spec 24): the compositor, the shell and the portals belong in session.slice (CPUWeight 1000, never ended by oomd);
  - every app in its own scope named app-<something>.scope under app.slice (oomd ends the heaviest scope on swap or sustained pressure; each scope is limited to 4096 tasks);
  - helpers that can wait in background.slice (CPUWeight 30). logind is the only seat owner in the product image: seatd is in the TEST image only and will be removed from the product (T140).
  - Checked on the lab machine on 2026-12-18
- 2026-12-23T19:35Z reworded the goal; it was:
  - D86 (owner, 2026-12-17): "It's all about predictability. A single app should never be able to crash or take over the DE. The DE itself always takes priority."
  - First a design (Q201) that names each way an app could break that today or later, and what holds against it:
  - no app code in the compositor's or the shell's process (the menu bar gets an app's menus as data, D80);
  - the shell never waits on an app to draw a frame or answer input;
  - the compositor and shell ahead of apps for processor, memory and graphics time, and the last to be stopped when memory runs out;
  - an app that floods requests, opens windows without end or holds a grab;
  - the return to the desktop (D84).
  - Resource limits are the base system's, so that part is agreed with the OS coordinator.
  - Each guarantee ends as a check that tries to break it.
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: A design that lists the ways an app could crash, stall or take over the desktop, with what holds against each, put to the owner (Q201).
- 2026-12-28T23:50Z assigned: t2411-drag-stop
- 2026-12-28T23:50Z Handed out now that the paused apps (T1485) and their question (T2487) are there: first the list of what holds and what is missing beside the base's, then one check a guarantee.
- 2026-12-28T23:50Z started
- 2026-12-28T23:50Z Started: the list first, each way an app could crash, stall or take over the desktop, read in the source with the check that shows it.
  - On kit/t109-priority, from the tree of the desktop's sixty-eighth build.
- 2026-12-29T01:02Z The portal, on the build machine (run 20261229-005901-88ed): its clippy, unit tests and both of its checks pass.
  - Started again in the middle of a film, it goes on with the requests that were open, and with none of another front end's.
  - Each of the three was seen to fail: the open requests not kept, another front end's kept, long answers cut short.
  - The compositor's check of damage without end (run 20261229-005359-7e07): it grew by 0 MB, and by 95 MB with the fault (limit 20).
  - kit/joint-68 as it is now is merged into the branch (cbcb2698ca).
- 2026-12-29T01:26Z The workflow desktop on both processors (run 52422180342): build, clippy, unit tests, scanout and touchpad pass, and both of the new steps, turns and shares, on both renderers.
  - Red for three reasons, all of this branch, now repaired (5c8a302900) and being proven:
  - an older check with 6,000 surfaces in one app, more than the 2,048 an app may now have;
  - the same in the check of who holds many descriptors;
  - and the vendored crate was not on the list of notices.
- 2026-12-29T02:27Z The whole workflow desktop is green on both processors, 24 of 24 jobs (run 52430611784, b8d108c4ba).
  - Beside 1 and 4 programs that write without a pause a key takes 16 ms at the most, and another app is answered in 23 ms at the most.
  - At the limits, 2,046 parts of a window or 512 windows, another app draws as it does alone.
  - Three older checks made more in one app than an app may have. They stay within it now, each with the fault it is for or its own red run seen.
  - A trial that counts an app's objects ten times a second found no other (run 52430594767, arm64).
  - kit/joint-68 of 02:26Z is merged in again (4f7aca5061); that head is being checked on the build machine.
- 2026-12-29T02:31Z Handed in for the sixty-ninth: kit/t109-priority a81f835d2a.
  - The merged head passes clippy, 677 unit tests and the steps turns, shares, paused and buffers_held on both renderers (run 20261229-022706-d8df).
  - Left: the reading by both outside harnesses, a kit run for the portal and the feed, the landing.
- 2026-12-29T02:31Z checked: The desktop's share of Q201 is written beside the base system's (specs/32-guarantees-base-system.md, section 2.4): each way an app could crash, stall or take over the compositor or the shell, with what holds against it.
- 2026-12-29T02:31Z checked: A check for each guarantee, run against a deliberately hostile app (spinning, leaking, flooding, grabbing, never answering).
- 2026-12-29T02:33Z Handed in for the desktop's 69th build (branch head a81f835d2a) and read by the coordinator: the limits for an app, each app's turn, the last guard on the desktop's own memory, the log that nobody waits for, and the portal's files. Both outside readings have begun.
- 2026-12-29T02:46Z Both outside readings received and judged. Their repairs go in on the same branch before it lands; no third reading is needed.
- 2026-12-29T03:03Z The repairs after the readings are on kit/t109-priority (37cd632464), one commit each, not joined yet.
  - What holds there, seen in a private run on both renderers, each with its fault seen red:
  - a picture of a window's part counts from its window's commit until that of its end;
  - a commit counts as waiting until it is taken in;
  - after an app that was past its own limit, nobody else is ended before that one had time to go;
  - a line of the log that was cut ends before the next one;
  - a copy of the portal's service that has not the name says nothing to the compositor.
  - 683 unit tests of the compositor are green, and the steps shares and turns.
  - Still to come: held pictures and all other steps, on the desktop's workflow.
- 2026-12-29T04:19Z The desktop's workflow is green on both processors with the repairs in it (run 52439447181, at c8bcb202fe): 379 steps each, none unjudged.
  - Commits that wait for a picture still being drawn are counted right, one by one, on both renderers.
  - Both branches are one commit now, 4a82e420dc, handed in for the sixty-ninth joint branch.
  - To be read in the joint run: the part portal-dialogs, and the portal's step disks.
- 2026-12-29T04:21Z The whole work is read and joined into the desktop's 69th build: turns, shares, bounds, and the table in specs/32. The compositor's workflow is green on both processors.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T06:04Z checked: Checked by the coordinator and on main.
- 2026-12-29T07:44Z assigned: kit-coordinator
- 2026-12-30T05:33Z done

## Result

No app slows the desktop for the others: each gets turns and a share, with bounds on what it may ask for. On main with the 69th build (74d797e860).
