---
id: T809
title: Desktop: its parts in one program, the menu bar first
status: done
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-24T06:50Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

One program holds the desktop's parts: the menu bar first, then the overlays, the notifications, the dock and the launcher as each is built. Each part keeps its own folder and its own entries in the canvas; only the program that starts them is one.

It is one unit of the session. If it crashes, the session starts it again and windows are untouched (D86).

## Done when

- [x] The menu bar runs from the desktop's one program, with a place where the next part is added in one line
- [x] Killed while windows are open, it is back in under a second and the windows did not move; checked
- [x] The image starts that one unit; agreed with the base system's coordinator
- [x] The session's memory measured before and after on the test PC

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
- 2026-12-24T01:27Z The compositor's C heap, read on software GL (run gh-51481161907, x86_64, both commits, three plain readings each and one with every big block listed).
  - Our own code keeps one new big thing: the wallpaper's picture, 14 MB at 2560x1440. With a card it is the card's, not main memory.
  - The C library's part of the lead is real, but small here: once the wallpaper's picture was made and freed, the pictures of three windows (11 MB) go to the heap and stay there after the windows close. With no wallpaper, or with a fixed threshold, the heap does not grow.
  - Nothing of this comes to 57 MB. What is left is what the card's own driver asks the C library for, which software GL cannot show.
  - Next: the same reading on the test PC, with a second compositor that has no screen, beside the running one. The command is on trial on a hosted runner first (gh-51482577088).
- 2026-12-24T01:27Z Correction to the entry before this one, on the windows' 11 MB that "stay after the windows close": most of it was still in use when I read, 2 s after they closed (in use: 57.7 MB with the windows, 54.0 after). One window's picture (3.7 MB) was free and not given back until asked.
  - So what this run shows is where the blocks go after the wallpaper (into the heap), and only 3.7 MB of freed memory kept. It does not show that kept memory explains the 57 MB.
- 2026-12-24T01:33Z The reading for the test PC is tried and handed to the OS coordinator: a second compositor with no screen, beside the running one, seven short passes, about two minutes.
  - On the hosted runner (gh-51482577088) all seven ran, with the same figures as the run before, and nothing was left behind.
  - Not tried yet: beside a live session, and on a card.
  - Its limit: with no screen, the buffers a screen needs are not made.
- 2026-12-24T01:37Z Found: what holds the compositor's extra memory on the test PC. It is the card's driver, not our code (read by the OS coordinator with the script of this task).
  - When the driver has to compile the compositor's shaders, what it used for that stays in the process until it ends. A compositor with no screen takes 101 MB then, and 47 when the driver finds the shaders in its cache on the disk.
  - Five of five starts with an empty cache show it, with and without the wallpaper. It is memory in use (55.8 MB in 521 blocks, nearly all asked for by the driver's library), so giving free memory back does not help.
  - My lead was wrong as the cause: with the C library's threshold fixed, the same start still takes 101 MB.
  - The session that was read (450 MB) was the first start after an update, with its shaders written that same second. The reading before (422 MB) shows no such growth. So the two do not compare.
  - Still open: the reading of a second start, which the OS coordinator is taking. It also tells whether the development strip's 34 MB more has the same cause: every program that draws on the card grew in the driver's code and in other private memory. That is a guess until then.
- 2026-12-24T01:38Z A first look at a second start on the test PC (OS coordinator), only 8 s after it began, so not the figure to compare yet. In MB, against the first start after the update:
  - Compositor 75 (was 127), development strip 108 (139), the shell's program 112 (110 at the same early look; 142 after seven minutes).
  - Every program that draws on the card is smaller where the driver had compiled, so the strip's 34 MB more very likely has the same cause.
  - An image update does not empty the driver's cache: it has been kept since 21 December, and is added to when the driver or our shaders change. So the cost comes once per account at such a change, until the next sign-in.
  - Both the OS coordinator and I would build nothing for it; the kit coordinator decides. The full reading after ten minutes follows.
- 2026-12-24T01:38Z Correction to the entry before this one, on the shell's program: 112 MB at the second start against 110 before the restart, so its total is not smaller. Only its C heap is (13 MB, was 27).
  - The 110 is what the OS coordinator gives as the figure before; the 142 is from the reading seven minutes after the first start. Why it went from 142 to 110 in between is not known to me.
  - So it is the compositor, the strip, Tasks and Demo whose totals are smaller, not every program.
- 2026-12-24T01:38Z The kit coordinator has decided: nothing is built for the driver's memory. It lasts one session after a change of the driver or our shaders. The page of this task says it, with the figures, once the second start is read in full.
  - The shell's 142 and 110 MB are explained (OS coordinator): its process was killed for the restart test between the two readings. 142 was its first start, which had to compile; 110 a later one, with the shaders there. The strip was never started again and stayed at 139 to 142. Nothing was swapped out.
- 2026-12-24T01:38Z checked: The image starts that one unit; agreed with the base system's coordinator
- 2026-12-24T01:38Z Item 3 is true: main's image (1.20261223.4324, the desktop at 829a6291c) starts the one program, as one piece file made from its own declaration (os/elements/kit/launcher.bst), as agreed with the OS coordinator.
  - Seen on the test PC: the reading there shows the one program where the menu bar and the background were two.
- 2026-12-24T01:38Z blocked: Nothing to build here now. Two things are awaited: the full reading of the session's memory at a second start on the test PC (os-coordinator), and T808's step 2 on main, for the second part.
- 2026-12-24T01:48Z The memory after, at a second start on the test PC, ten minutes after it began, with the same three apps (OS coordinator): 340 MB for the desktop against 422 before, so 82 less.
  - The one program is 114 where the menu bar and the background were 214. The strip is 112 (106), the compositor 75 (66), the painter 35 (32).
  - The strip's 34 MB more at the first start is gone, so that was the driver too.
  - What it does not show: the reading before was after 6.6 hours, this one after ten minutes. One after some hours is still to come.
- 2026-12-24T01:48Z checked: The session's memory measured before and after on the test PC
- 2026-12-24T01:48Z The page of this task says it now, with the figures and the rule not to read the desktop's memory at the first start after an update: kit/t809-memory, 6b865de8d, from main. The header of the reading script says the same. Text and one comment only, no run.
- 2026-12-24T01:48Z blocked: Nothing to build here now. The page's text waits to be landed (kit/t809-memory, kit coordinator). Then the second part of the program, once T808's step 2 is on main.
- 2026-12-24T01:53Z The kit coordinator lands the page (6b865de8d) as a document. The task stays open for the program's second part.
- 2026-12-24T01:53Z blocked: Waits for T808's step 2 on main: then the program's second part is added. Nothing else to build here.
- 2026-12-24T01:54Z Correction: this task no longer waits for T808. Its second step has been on main since 2026-12-23T20:08Z (f788a470b); my lines since then that said otherwise were out of date.
  - The program's second part is the launcher (T972). It is written, as one more line in kit/apps/shell/src/main.tsx on kit/t972-framework, and lands with the sixth joint tree.
  - Left here: once it is on main, see that adding it was one line and that both parts come back after the program is killed; then the task can close.
- 2026-12-24T01:54Z blocked: Waits for the launcher (T972), the program's second part, to land with the sixth joint tree. Nothing to build here.
- 2026-12-24T01:54Z Read in the launcher's branch: its part is one line in the program, with two imports, its package among the dependencies, and a small file of 11 lines (onLauncherWanted.ts) that brings it back when its key is pressed.
- 2026-12-24T03:47Z The second part is on main: the launcher (75fefd574, landed with b6fe0bf4e), and this task's page with the memory (638ce360f).
  - Read in the landing's kit run (51486420154, green; the tested tree and what landed are the same in kit and desktop), arm64:
  - Killed, the program is started again and the bar is back at 469 ms; its thread ended, 534 ms. No window moved.
  - A launcher that throws each time is left out and the bar stays. Its key has it tried again, the program is ended once for it, and the launcher then opens in the program that was started again.
  - Adding the part was one line in the program, with its imports, its package, and one small file for its key.
  - Not read: the shipped program killed and then its launcher opened (the check does that with the test build), and the restart time and the memory on the test PC with two parts. The 428 ms and the 340 MB there are with the bar alone.
  - Nothing is left to build here. Ready for the kit coordinator to close.
- 2026-12-24T03:47Z blocked: Finished on this side: waits for the kit coordinator to close it.
- 2026-12-24T03:53Z done
- 2026-12-24T06:29Z The reading after some hours, which the page still calls open (OS coordinator, test PC, the bar alone in the program): 345 MB after 4 h 50 min of a quiet session, against 340 at ten minutes.
  - The program is 119 (114), the compositor 75, the strip 112 and the painter 35, each as before.
  - So the 82 MB less than before is not because the session was young: after hours it is 77 less.
  - The page gets this together with the reading of the image that has both parts, which comes next.
- 2026-12-24T06:39Z The restart with both parts, on the test PC with its card (OS coordinator, the desktop at b6fe0bf4e, once): the shipped program killed, the bar's first picture is back 419 ms after the compositor missed it. Its space was held and no window moved.
  - Then the launcher opened at its key, with all five apps and their icons. That was the case no check covers.
  - The 419 counts from when the compositor noticed; the 428 with the bar alone counted from the kill, and noticing took 68 to 88 ms there. So with both parts it is about half a second from the kill, still under one second.
  - The memory with both parts follows.
- 2026-12-24T06:39Z Kill on the lab PC with the bar and the launcher in one program (image of f63033f09, second session): the bar's first frame is back after 419 ms (428 with the bar alone), its space held, no window moved; the launcher then opens with all its apps. The memory follows.
- 2026-12-24T06:48Z The memory with both parts, on the test PC (OS coordinator, the desktop at b6fe0bf4e, nine minutes into a session nobody touched): 339 MB, against 340 with the bar alone and 422 before.
  - The program is 117 MB with the launcher ready in it, 114 without. On the card it holds 45 in place of 32.
  - The launcher had not been opened in that session, so what it takes once opened is not read.
  - The page has all of it now, with the reading after hours and the restart: kit/t809-memory-parts, 050e440c4, text only, no run. It waits to be landed.
- 2026-12-24T06:50Z The last reading is on the page on main (54fa435e7): 339 MB for the desktop with the bar and the launcher in its program, against 422 before.

## Result

The menu bar and the launcher run as one program on main (sixth tree, b6fe0bf4e). Killed, the program is back with the bar in 469 ms and no window moves; a part that keeps failing is left out and the rest stays.

On the test PC the desktop took 340 MB in place of 422 with the same three apps, with the bar alone in the program. The reading with both parts, and of a restart there, is on the OS coordinator's list.
