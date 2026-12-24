---
id: T809
title: Desktop: its parts in one program, the menu bar first
status: in-progress
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-24T01:23Z
blocked: Nothing to build here now. The image starts the one piece with the desktop's next pin (os-coordinator, launcher.bst in that same commit; main's pin is still 96c35739, from before the program). The memory on the test PC is measured after it. A second part waits for T808's step 2, which is not on main yet.
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

One program holds the desktop's parts: the menu bar first, then the overlays, the notifications, the dock and the launcher as each is built. Each part keeps its own folder and its own entries in the canvas; only the program that starts them is one.

It is one unit of the session. If it crashes, the session starts it again and windows are untouched (D86).

## Done when

- [x] The menu bar runs from the desktop's one program, with a place where the next part is added in one line
- [x] Killed while windows are open, it is back in under a second and the windows did not move; checked
- [ ] The image starts that one unit; agreed with the base system's coordinator
- [ ] The session's memory measured before and after on the test PC

## Log

- 2026-12-23T12:36Z started
- 2026-12-23T12:36Z Read D236. Working on the design only: how a part is written and started, what an error in one part does, how the program comes back, and what the bar's checks become. The interface is to be agreed with the agent of T808.
- 2026-12-23T12:41Z The design is written and pushed: kit/docs/proposals/desktop-program.md on kit/t809-desktop-program. Nothing is built or measured.
  - It uses the first shape of T808 and the coordinator's rulings of today: an error stops at a part, a timer that throws is logged and the program goes on, a part that keeps failing is left out.
  - Found on main while reading: when the bar's thread ends, its process stays alive with a dead bar, and the compositor restarts only a process that has ended.
  - Asked of the coordinator: who writes the part's boundary, and whether the compositor's limit of three restarts a minute should stay for the one program.
- 2026-12-23T12:41Z Agreed with the agent of T808: it gives the surfaces, known by their names; this task gives the part's boundary, the handler for timers and promises, and the process ending when its thread does. The page says so.
  - Waiting for the coordinator's ruling before any code.
- 2026-12-23T12:50Z Both rulings are in, and the work has started.
  - The kit coordinator: first the exit alone, on a small branch from main; then the part's boundary. The restart limit goes: the compositor waits longer each time and never stops.
  - The OS coordinator: one piece file, no unit. When a program is killed for lack of memory the whole session would end today; the base's coordinator adds the setting that prevents it (T704).
- 2026-12-23T12:50Z First step written, on kit/t809-exit, not compiled yet:
  - A piece whose JavaScript thread ends now ends its process with status 1, so the compositor starts it again. Before, the bar stayed on screen and answered nothing until the session ended.
  - The same holds for an app kept without its window.
  - The compositor starts a piece again after 100 ms, then after twice as long each time, 30 s at most, and never gives it up.
  - Next: the build and the checks this touches, on the remote machine.
- 2026-12-23T12:55Z The part's boundary is written, on kit/t809-desktop-program. Its types check; its tests have not run yet.
  - A part that throws is mounted again in the same update, then after 1, 2 and 4 s, and is left out at the fifth failure in a minute.
  - Its reserved space stays, empty, while it is away.
  - In a program with parts, an error in a timer or a promise is logged and everything goes on.
  - The compositor's change is in a workflow run (51336601307). The remote machine's queue is 13 jobs long, mine last.
- 2026-12-23T12:58Z The program is written, on kit/t809-desktop-program (23e84c08f, with the exit merged in). Its types check. None of its checks has run yet.
  - kit/apps/shell mounts the menu bar as its first part. The next part is one more line there.
  - The bar's own check now starts the program. A new check makes parts fail on demand, and kills the program under our compositor with two windows open.
  - The battery was measured on the laptop: 3.3 ms, 3.6 ms at worst, once a minute. Its reads stay as they are.
  - One remote job for all of it is queued (20261223-125837-67df). I stopped my earlier one, which had not started.
- 2026-12-23T13:01Z The compositor's half of the exit is checked: run 51336601307 on 92cca997e is green, both renderers.
  - A piece killed five times in a row came back after 0.1, 0.2, 0.4, 0.8 and 1.6 s.
  - The kit half has not run yet: a kit run is asked of the coordinator, and a remote job is queued.
- 2026-12-23T13:57Z The exit is ready to land: kit/t809-exit, 56dcbd750.
  - Its kit run (51338623867) and its compositor run (51336601307) are green, x86_64 and macOS included. The four new lines ran and passed on both processors.
  - The remote job for the program and the part's boundary is running now.
- 2026-12-23T14:01Z The remote run on 23e84c08f read: shell, lifetime and menubar all pass with the program; 99 checks pass, 2 fail.
  - Both failures were mistakes in the program's own check: it looked for an empty surface in the wrong way, and it took so long over each picture that it never saw the bar gone.
  - Fixed, and one case added: the program's JavaScript thread ends under our compositor, and the compositor starts it again. Second remote run started.
- 2026-12-23T14:07Z The coordinator started hosted runs of the program's head 50c4cb575: kit 51351669049 and desktop 51351685650.
  - They do all that my queued run on the build machine was for, so I stopped that one (it was 15th in line).
- 2026-12-23T14:34Z Hosted runs on 50c4cb575 read. Kit (51351669049): every arm64 and macOS job passed; x86_64 is still building.
  - All seven of the program's checks pass on arm64: killed, the bar is gone after 51 ms and back after 456 ms with neither window moved; its JavaScript thread ended, 53 ms and 460 ms.
  - The second one is what the exit still lacked: our compositor starting a piece again after its thread ended.
  - Desktop (51351685650): 1 line red, not of this task: calloop's warning about a source that is gone (T683's menu check). main already leaves that warning out.
- 2026-12-23T14:49Z On it again after the stop of all sessions.
- 2026-12-23T15:03Z x86_64 of the kit run 51351669049 read: green. The five of the program's checks that need no compositor pass there; the two under our compositor are not judged on x86_64 (it is built on arm64 only) and passed on arm64.
  - The exit is on main (a3f1bf9bf). main is merged into the program's branch: head adc72d254, one kit run on it going (51363446730).
  - No desktop run: with the exit landed, the branch changes nothing that workflow checks (its own list of files).
- 2026-12-23T15:06Z The first half is on main as a3f1bf9bf: a piece whose thread has ended ends its process, and the compositor starts it again. The program itself is adc72d254, its run is going.
- 2026-12-23T16:46Z Written late: the entries from 15:20Z to 16:17Z never reached this file, a mistake in how I called the tool. What happened, in order:
  - 15:20Z: run 51363446730 on adc72d254 was red. Two checks that landed on main since the branch still used the bar's old program: the desktop's pictures (T810) and the menu bar's start without a display.
  - 15:20Z, a mistake of mine: a check of the parts' build steps started a compile of the system helper on the owner's Mac, for about two minutes. Stopped, and its folder in my worktree removed. About 30 crates it fetched stay in the shared cargo cache. The coordinator was told then.
  - 15:26Z: both checks start the desktop's one program now. Pushed 3a229d2d5 with main merged, one run on it, 51368569000.
  - 16:00Z: its arm64 logs read whole: green, 4,120 PASS, no FAIL, four UNJUDGED. Killed, the bar is gone at 49 ms and back at 457 ms; its thread ended, 80 and 527 ms; no window moved.
  - The four desktop pictures against those of T810's run, pixel by pixel: only the clock's digits differ.
  - 16:16Z: x86_64 is green but for one line, a live-query test of T806 that this branch does not touch. Its author has it: a slow disk gives the same failure, and the test is corrected on kit/t806-slow-commit.
  - Ready to land since 16:00Z: 3a229d2d5. The coordinator has it.
- 2026-12-23T16:53Z The program is on main as 303a51168 (16:20Z). Compared with the branch's head 3a229d2d5, file by file: nothing is missing.
  - Left here: the image starts the one piece (with the next pin of the desktop, launcher.bst in that same commit), the time and the session's memory on the test PC, and a second part once T808 is in.
- 2026-12-23T18:33Z checked: The menu bar runs from the desktop's one program, with a place where the next part is added in one line
- 2026-12-23T18:33Z checked: Killed while windows are open, it is back in under a second and the windows did not move; checked
- 2026-12-23T18:33Z Items 1 and 2 are true on main (303a51168).
  - Item 1: the bar is one line in kit/apps/shell/src/main.tsx, and the next part is one more.
  - Item 2: killed with windows open, it is back at 457 ms and no window moved (run 51368569000, the program's checks under our compositor).
- 2026-12-23T18:33Z blocked: Nothing to build here now. The image starts the one piece with the desktop's next pin (os-coordinator, launcher.bst in that same commit; main's pin is still 96c35739, from before the program). The memory on the test PC is measured after it. A second part waits for T808's step 2, which is not on main yet.
- 2026-12-23T21:59Z For the image's half, from T972 (the launcher): the desktop's program has a second part, the launcher, and its piece file one line more.
  - The line is `launcher = com.rougeos.Shell.launcher`. kit-react writes it from the program's declaration (`launcherSurface` in kit/apps/shell/package.json), as it does `feed` and `keys`, so nothing is written by hand.
  - A piece file without that line gives a desktop with no launcher: the compositor then leaves Command-Space to the apps.
  - The compositor's half is in the fifth tree; the part itself is on kit/t972-framework and lands after it.
- 2026-12-23T23:53Z The memory before, on the test PC with its graphics card, read by the OS coordinator with the script of T323 (main's image of fef56bfad, the desktop running for 6.6 hours). In MB, shared memory shared out:
  - The desktop: 422, the same in three readings; the card holds 162 more.
  - Compositor 66, menu bar 111, development strip 106, background 103, painter 32, the system service 1.7.
  - This is the state before the one program and before the compositor's own wallpaper (T810): the three programs are still separate.
  - About 70 of each of the three goes to the graphics driver, Node and V8, by the OS coordinator's reading, and one program would pay it once.
  - Without a card, on the build machine, the same state was 492.
  - Still missing: the same reading after, once the PC runs an image that starts the one program. It comes with the bar's restart time.
- 2026-12-24T01:13Z Reading on the test PC (OS): the desktop's memory 7 to 8.5 minutes after its start is 450 MB shared out, against 422 for the image before, which had run 6.6 hours. The one program pays: 142 MB where bar and background were 214. The compositor is 128 where it was 66: its C heap holds 63 MB against 7.5, from the start, not growing. The cause is not known; t430-menubar looks for it.
- 2026-12-24T01:17Z The bar's restart time on the test PC (read by the OS coordinator, image 1.20261223.4324, its process killed three times, 5 s apart), from the kill to its first picture: 428, 500 and 687 ms.
  - A single crash costs 0.43 s: about 0.08 s until the compositor sees the end, its own wait of 0.1 s, and about 0.2 s of start.
  - The wait doubles each time (0.1, 0.2, 0.4 s): the three counted as in a row, though the program had run for 5 s in between.
  - Its place on the screen is held from the 4th ms on, and the bar is right in the picture after the third.
- 2026-12-24T01:17Z The compositor's 57 MB more of C heap: looking for the cause, no repair yet.
  - Known from the two readings: all of it is in the C library's main heap (7,664 kB before, 64,856 after); its other private memory is unchanged.
  - A lead, not proven: since T810 the wallpaper is made in main memory at the first frame (14,400 kB at 2560x1440), given to the card and freed. After such a free the C library keeps later big blocks in its heap and gives less back. That alone does not explain 57 MB.
  - Running: both commits (96c357391, 829a62914) in turns on a hosted x86_64 runner with software GL, with the wallpaper off and with a fixed threshold as controls, and a list of every big block and who asked for it (gh-51480932650).
- 2026-12-24T01:23Z On the lab PC (1.20261223.4324), the menu bar's program killed three times: its first frame is back after 428, 500 and 687 ms. Its place on the screen is held from the 4th ms on.
  - Of it 68 to 88 ms until the compositor has seen the end, 100, 200 and 400 ms of the compositor's own wait, about 0.2 s of start.
