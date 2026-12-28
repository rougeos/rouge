---
id: T1887
title: Apps: Tasks crashed once as it started, with the desktop alive
status: done
owner: t1887-start-crash
area: kit
created: 2026-12-27
updated: 2026-12-27T20:22Z
parent: T426
---

## Goal

An app of ours does not crash as it starts.

Seen once, in main's run 52030909826 (x86_64, the image of 29d4c7774, the thirty-third desktop), in the test that opens the desktop with its first windows (G7):

- Tasks had started 0.9 s before and had just written "showing" its sample. 36 ms later it ended with a segmentation fault, in a thread named WorkerThread.
- Its window was already known to the desktop and had no picture yet. The demo, started with it, was fine.
- The compositor was alive the whole time, so this is not the case of T1583 or T1522. The session had become active again 0.6 s earlier: the card and the input devices were opened just then.
- The unit does not start Tasks again, so the person would see no window.

The same test passed with the same desktop in the full run before it (52017867956), so it is rare.

## Done when

- [x] The cause is found, or the start is repeated often enough on both architectures to say how rare it is
- [x] An app that starts beside another one never crashes in that repeat

## Log

- 2026-12-27T01:14Z assigned: t1887-start-crash
- 2026-12-27T01:14Z Read from the journal: the thread that crashed is the one that runs the app's own JavaScript (Node names a Worker so), not the one that draws. That leaves V8 or our native module, called from it.
  - There is no stack. An agent repeats the start on hosted machines with dumps on, and the image's test is asked to keep one.
- 2026-12-27T01:14Z started
- 2026-12-27T01:17Z Branch kit/t1887-start-crash: a hosted x86_64 loop (Tasks + demo, headless compositor, image's module features with symbols); a preload handler runs gdb on a crashing process since the job cannot keep cores. First trial job started to prove the dump.
- 2026-12-27T01:33Z From the image tests kept so far: the machine log of G7 in about 28 earlier runs (desktop 12 to 32) was searched for the kernel's line about a program that crashed. Only main's run 52030909826 (desktop 33) has it.
  - Run 51929058946 (first attempt, desktop 23) also lost Tasks before its first picture, but with no such line: that program ended by itself, so it is not this crash.
- 2026-12-27T01:37Z Proof done on hosted x86_64 (runs 52036925522, 52038178453): a SIGSEGV sent to the app's WorkerThread gives a gdb stack of every thread with our function names. Four lanes started, 29 min each: idle, two processors busy, four busy loops, glibc malloc checking (52038988060, 52038996087, 52039004692, 52039011759).
  - Seen in the reading: between "showing" and the first render, the app's thread runs git synchronously three times (taskTool in answerWith, createWith, replyWith).
- 2026-12-27T02:14Z First round, hosted x86_64, no crash: 7,898 starts of Tasks and 7,898 of the demo beside it (runs 52038988060 idle 2,258; 52038996087 two processors busy 1,861; 52039004692 four busy loops 1,681; 52039011759 malloc checking 2,098). Every one drew its first frame.
  - Second and last round started: files dropped from the page cache before each start, no git on the path, three more apps starting beside them, V8 collecting far more often.
- 2026-12-27T03:29Z Second and last round, hosted x86_64, no crash. Runs: cold files and two processors 52042945179 (1,598 starts of Tasks), three more apps starting beside 52042960548 (1,417), V8 collecting far more often 52042966489 (1,941), no git on the path 52046908260 (2,072).
  - In all: 14,926 starts of Tasks, none crashed, every one drew. That puts the rate in this loop under about 1 in 5,000 (95%). The demo started beside it each time, no crash either.
  - Cause not found. The loop differs from the image: official Node build (the image builds its own), headless compositor without the shell's pieces, no service manager, no fresh boot. aarch64 not run.
  - Stopped here as the brief says. The way left is a dump from the base's test.
- 2026-12-27T03:30Z Two rounds, 14,926 starts of Tasks on x86_64 test machines in eight ways (idle, busy, checked memory, cold files, more apps beside it, and more), with no crash. The cause is not found, and nothing is repaired.
  - The trials would have seen one: a crash made on purpose gave a stack with our own names in each way.
  - Not like the image: Node came ready built, there was no service unit and no fresh start of the machine. arm64 was not run.
  - Seen by the way: Tasks runs git three times, one after the other, before its first picture. That is for the review of performance (T1394).
- 2026-12-27T03:30Z blocked: The base system's test keeps a stack when one of our apps ends (T1888). The next crash then says where it was.
- 2026-12-27T04:23Z It happened a second time, in the image test of 52047717443, with the thirty-third desktop again: the same thread, about 60 ms after "showing". No stack: the test's folder for them was too small, which is repaired.
  - On the test PC, with the image's own Node and the same desktop: 256 starts of Tasks beside the demo, every one reached its window, none crashed.
  - So far only the image test's machine has it, 2 times in about 37 runs. The thirty-fifth desktop has had one run there, without a crash.
  - The next crash there leaves its stack and the kernel's line with the module and the place in it (T1888). The test is then repeated until one comes.
- 2026-12-27T06:53Z Four more runs of the image's test keep a stack now (T1888): no crash of Tasks in any of them. What they caught was another program, the power service, with a cause of its own.
- 2026-12-27T17:50Z It happened a third time, and this time with its stack: the image test G7 in run 52140463555 (base/first-dialog, x86_64, thread WorkerThread, 54 ms after "showing"). Two threads of Tasks met:
  - The app's own thread starts git (`spawnSync`), so it forks. glibc first runs the fork handlers that libraries left with it. One is the NVIDIA library's (libGLX_nvidia, then libnvidia-glcore), and it crashes at a lock (pthread_mutex_lock).
  - At that moment the drawing thread asks Vulkan what there is (vkEnumerateInstanceExtensionProperties). Vulkan's loader opened the NVIDIA library, found it of no use here (no such card) and is closing it: dlclose, in the library's own clean-up.
  - So the fork handler runs on what is just being taken down. That fits what was seen before: only at a start, only within the first 0.1 s, only where the NVIDIA library is in the image, and none in the hosted loop.
  - The stack is in that run's log of the job "integrity play", the core in its report (cores/core-2587.zst).
  - What would end it, for whoever takes it: no process started by the app's thread until the drawing thread has its graphics, or the NVIDIA entry left out of Vulkan's search on a computer without such a card.
- 2026-12-27T18:03Z unblocked
- 2026-12-27T18:03Z Took up the repair, as the coordinator asked: first the loader, glibc and libuv sources at the image's versions, then a short plan. New branch from origin/main.
- 2026-12-27T18:05Z Read the loader, glibc, libuv and renderer sources; plan sent to the coordinator, waiting for the answer before any repair.
  - The loader closes a driver that refuses each time it is asked what there is; fork handlers of a library stay while its destructors run; Node on Linux starts every program with fork.
  - Proposed: the loader's own switch that stops it closing libraries, and a check with a test driver of ours that fails on main.
- 2026-12-27T18:14Z Coordinator's answer: the check first, then the loader's switch, not a wait for the renderer. Starting on the test driver and the part.
- 2026-12-27T18:18Z Plan answered: first a check that is red every time, then the loader's own switch that never closes a driver. The app's code does not wait for the drawing, which would cost every start time. What a program started by an app inherits, and which loader a Flatpak app uses, are checked too.
- 2026-12-27T18:23Z Check written (a refusing driver of ours with a fork handler; an app that starts programs from its first line). First run 52151071078 judged nothing: with no graphics card the renderer never opens Vulkan, and the check said so (driver asked 0 times). The check now takes the GPU from the start. Repair committed: the loader is loaded with its no-closing switch set, before the app's thread, and the switch is taken out again. Job running: check against main's sources then against the repair, the loaders, start times.
- 2026-12-27T18:39Z Run 52151925195, both built on one runner: the check against main's sources red 10 of 10 (the app dies at its first program start), against the repair red 0 of 10. The container's loader (1.4.341) closes the driver 4 times without the switch and 0 with it. Start medians of 20: first frame unchanged; resident memory +0.3 MB on the CPU painter, +21.5 MB on the GPU one through the loader (lavapipe, this container), to be broken down by file. A follow-up run is measuring that, the Flatpak runtime's loader and the slow-constructor trial.
- 2026-12-27T18:59Z The switch's memory is read: 22 MB more resident on the graphics path with the test container's drivers, of which 21 are the drivers' own files that apps share, and about 4.6 are an app's own. Accepted.
- 2026-12-27T19:01Z Coordinator (#14029) accepted the memory cost and the switch. Merged kit/t2140-shorter-framework (32f61f7cd); the part is in shard 6, the shortest by that branch's run (738 s). Image and Flatpak runtime 26.08 both carry loader vulkan-sdk-1.4.357. Slow-constructor trial: not red, 0 programs started during the driver's 300 ms set-up in 5 runs (the app's first program starts after it), so the window was not reached, which is not the same as safe. Hand-in checks running (52156463434).
- 2026-12-27T19:01Z Seen in the real Flatpak runtime (run 52156245994): Platform 26.08's own libvulkan 1.4.357, read from Flathub, closes the refusing driver 4 times without the switch and 0 with it, and says 'library unloading is disabled'. The image pins the same loader version (vulkan-sdk-1.4.357.0); its own build was not run.
- 2026-12-27T19:22Z Hand-in checks on a hosted x86_64 runner (52156463434): clippy clean; the program-starting parts 442 pass, 0 fail; Tasks' behaviour 119 pass, 0 fail. Not judged there: every half that needs our compositor (it does not build in that container, libudev missing), so the whole kit run is started on the branch for them.
  - For the performance review: the first question to the Vulkan loader takes 15.1 ms with the 13 drivers listed against 8.2 ms with one (medians of 20, test container, no card).
- 2026-12-27T19:30Z For T1394: a program's first question to the Vulkan loader takes 15.1 ms with the test container's 13 drivers listed and 8.2 ms with one (median of 20 each, no graphics card).
- 2026-12-27T19:30Z Ways of starting, and whether the switch is set before a driver is loaded:
  - installed apps and desktop pieces (kit-react launcher of the image): yes, through launch.mjs, before the app's thread;
  - kit-react start and dev, so the canvas and Tasks in development: yes, launch.mjs (the dev worker runs in that process);
  - an app as a Flatpak (framework start): yes, launch.mjs;
  - a Rust program: yes, at the backend's run_loop, not at its first line; there is no Rust app entry point yet, one can call keep_graphics_drivers first;
  - code that loads the native module itself without the launcher and draws no window: no.
  - A program an app starts does not get the variable (read from a child of the JavaScript side; the Rust side's environment has it unset too). A program started by the bus gets the bus's environment, not the app's.
- 2026-12-27T19:30Z Other libraries that close (read, not tried):
  - EGL (libglvnd) closes a maker's library when EGL is torn down or that library fails to load; our release build on Linux draws through Vulkan only and does not load EGL for drawing.
  - Video: libva opens its drivers so that closing does not unmap them; our renderer never closes GStreamer. GStreamer's own handling of its plugins was not read.
- 2026-12-27T20:22Z checked: The cause is found, or the start is repeated often enough on both architectures to say how rare it is
- 2026-12-27T20:22Z checked: An app that starts beside another one never crashes in that repeat
- 2026-12-27T20:22Z done

## Result

On main with 263f8fea7. The cause: an app started another program at the very moment a graphics driver was being closed, and the new process waited for ever or ended. Our apps now keep the drivers in place, and Tasks asks for its tool at the first write and not as it starts.
What it costs: about 22 MB with the test container's 13 drivers, most of it files that all apps share; 0.4 MB at most on a machine without a card, where only the loader stays.
Not covered: a program started during a driver's slow set-up. The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600.
