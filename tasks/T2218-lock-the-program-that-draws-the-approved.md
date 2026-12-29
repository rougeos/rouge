---
id: T2218
title: Lock: the program that draws the approved lock screen
status: in-progress
owner: t2218-lock-program
area: kit
created: 2026-12-27
updated: 2026-12-29T18:53Z
blocked: The test computer: one look at the lock screen there, beside the approved pictures. The program is on main and in the images.
parent: T1276
---

## Goal

Today a locked desktop shows the compositor's own cover: a plain color, a padlock and a field with dots. The lock screen that the owner approved exists only as a prototype.

This is step 5 of the design page (`desktop/compositor/docs/proposals/lock-and-sign-in.md`, sections 4 and 12): a program of its own, `kit/apps/lock`, started by the compositor, that draws the approved look with the real time and person, the field at the bottom (T1618).

It never sees the password. When it dies or hangs, the cover takes its place and unlocking goes on.

The shared pieces of the lock screen's look come from the setup's draft (T1945).

## Done when

- [x] The lock program draws the approved look over the locked desktop: time, person, field with its dots, Caps Lock, the wait that is left, on every display
- [x] Killed, stopped or missing in the middle of a password: the cover stands, the dots go on, the password still opens
- [x] No letter of the password ever reaches it, and it has no word for "unlock"; a letter typed while one of its menus is open is in the field
- [x] What it may say to the compositor is read by both outside readers before it lands
- [ ] Pictures against the approved ones, and seen on an image

## Log

- 2026-12-27T22:36Z assigned: t2218-lock-program
- 2026-12-27T22:36Z started
- 2026-12-27T22:41Z The plan for the three hand-ins is with the coordinator: the shared look, the line between the compositor and the program, the program.
  - No code is written before the answer. The branch is kit/t2218-lock-program, with no commit yet.
- 2026-12-27T22:47Z The coordinator's answer: the plan holds, the shared look begins now, the line after it.
  - Changed: a sleep waits at most 0.3 s more for the program's picture once the screen is seen locked; the first frame after a wake never shows an old time as if it were now.
- 2026-12-27T22:50Z Plan accepted, in three parts: the shared look as a package, the line between the compositor and this program, the program itself. A sleep never waits for this program longer than 0.3 s; the compositor's own cover stands in for it.
- 2026-12-27T23:13Z Hand-in 1, the shared look (`kit/packages/lock-look`), is at d5ebc960d on kit/t2218-lock-program.
  - Job gh-52184357277 drew every prototype from the package and as main has them, and compared pictures byte for byte and props one by one.
  - 248 of 252 pictures are the same. Two are the held 'signing in' entry: only the edge pixels of its four rounded corners differ, by 8 of 255 at most, because it now uses the same black stage as the moving entry. Two are the emoji picker, which prints its own measured time.
  - Both faults put in on purpose were seen (24 pictures, 14 props). The parts lock-screen and prototypes: 0 failures, five motion timings UNJUDGED on that runner.
  - The whole kit workflow is started on both types.
- 2026-12-27T23:29Z Hand-in 2, the line: the second build compiles, 496 unit tests pass, clippy is clean (job gh-52187090366, arm64).
  - Two lines of the new check were red, both by a fault of the check: it read the window's color at the point where the pointer stood. One more part of it stopped with an error of its own. Repaired.
  - Running: the third build with ten steps of the check on both renderers (gh-52188277100), and fourteen planted faults (gh-52188282389).
  - The line now names every output, the main one first, so that the program needs no list of its own.
  - Hand-in 3 is begun: the program's end of the line, its declaration, and a question the framework did not have: whether every surface has given the compositor its picture (surfacesHanded). A frame's presentation does not say it: the compositor shows nothing of the program before the program has said that it drew.
- 2026-12-27T23:41Z Hand-in 2, third build: one red of all its checks, and a true one.
  - The clock that gives the program 0.3 s at a sleep was not ended with that sleep, so a second sleep right after the first could end the wait early. Repaired, and planted as a fault of its own.
  - Two checks are sharper: a picture of before the screen was open is refused for that and not for being late, and faults are planted in groups that do not hide each other.
  - One word more in the line: the name of the layout that the keyboard types with, because only the compositor knows it and the approved bar shows it.
  - Running: the planted faults again (gh-52189627404) and the desktop's whole workflow on both types, at 4fa122e99.
  - Hand-in 3: the program's components, controllers and drafts of its texts are written; its Rust side is not compiled yet.
- 2026-12-27T23:50Z Hand-in 1 (the shared look) is reported for landing: d5ebc960d.
  - Its whole kit workflow is green on both types (run 52186510949). The column's motion timings are unjudged there, as in main's last green run.
  - Hand-in 3: the program's first build and its trial under our compositor are running as hosted jobs.
- 2026-12-27T23:57Z Hand-in 2, the line: the whole desktop workflow at 4fa122e99 had two true reds, both repaired in 0ffc774bc.
  - The keyboard layout's name was empty outside a session, because only a session follows the person's layout. It is now read when the compositor starts.
  - The check of the names left in the plain program did not know the line's own variable, ROUGE_SHELL_LOCK.
  - Three planted faults of the second round were not seen: two checks were too patient (a late answer closed the menu or brought the cover before the check looked) and one stopped the step. The checks are tighter now, and the third round is running.
  - Main f92f43261 is merged (hand-in 2 alone with it: 9befc8878).
  - Hand-in 3: the Rust side passes (job gh-52190479526: kit-core, 106 of the backend's tests, clippy 0). The program builds, 385 KiB. Its first pictures on the canvas are as the approved ones, but for the battery's sign, the layout's name and the two buttons that wait for T2219.
- 2026-12-27T23:57Z Hand-in 1 is accepted by the coordinator (d5ebc960d).
  - Not seen by any check, and why:
  - Right to left: the framework cannot be set to it today, so no picture can be made.
  - The gold on a graphics card: the runners have none and draw its plain form; only the numbers sent to it are compared.
- 2026-12-28T00:19Z The check of the line between the compositor and the program sees all 18 of its planted faults (gh-52193101256 the last of them).
  - The trial of the program showed gaps in what it says of a wait; repaired on the branch at 8585b18e4, not checked yet:
  - a fourth wrong password brings a wait, and the program said only "Try again";
  - a wait that was over stayed on the screen, as no line comes for its end;
  - a busy service was shown as too many attempts;
  - hours were given in minutes, and a slow check said nothing.
  - The line now gives the time of a wait also when it is past, so the two are told apart.
- 2026-12-28T00:31Z The program's own check passed twice clean at 094a7a454 and saw 7 of its 9 faults (gh-52193555945); the other two moved the background, which stands still on the hosted machines, and are written anew.
  - The trial (gh-52193544385) found a true fault: a display that is connected just as the program starts put its picture on the main display and took the place of the one there, until the hang rule started the program again.
  - Repaired with a new prop of a shell surface, isDisplayRequired: it is on its own display or nowhere.
  - An error that nothing catches now ends the program, and it is started again.
  - The sleep looks as agreed: at the wake the approved picture without the time, then with it, never an old time.
  - All of it runs again on hosted machines at c198eafe0 (gh-52195446340, gh-52195461302).
- 2026-12-28T00:35Z Hand-in 2, the line between the compositor and the program, is with the coordinator to read: 080f512a8.
  - The desktop's whole workflow is green on both types, 8 of 8 parts each (run 52194033388, at 8585b18e4, which has T2209's piece of the compositor too).
  - All 19 planted faults are seen (gh-52194009581 the last).
- 2026-12-28T00:58Z The coordinator's reading of the line is worked in, at 4810ffda1 (the line alone) and da82f8b67 (with the program).
  - The page and the README say what the control socket of a test build tells, and that no program the lock's program starts has its socket.
  - New steps: a touchpad's fingers and two drags over the locked screen move nothing under it; the socket's end in a child; the accessibility bus is there while the wakes are counted. Their faults are running (gh-52198454322, gh-52198780987, gh-52198786599).
  - Correction of an earlier entry: an error in a timer always ended the program, by the framework's own rule. What was repaired is an error in a render.
  - The program's check was red once on a clean build (gh-52197644172): it began to count frames 1.5 s after the minute's turn, and the move of the digits took longer on that runner. It now waits until the new minute is drawn and at rest.
- 2026-12-28T01:02Z The first part, the look as a package, is on main with 1df86d3c0. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - The second, the line between the compositor and the program, is with readers who did not write it.
- 2026-12-28T01:34Z The line: main is merged (its dark screens and this program agree now: the dark waits for the picture without the time, in a step with both), and what the three readings asked for is written, each with its case in the step. Its checks run on both processor types (gh-52203033522, gh-52203046819). The drag's and the swipe's faults over the locked screen are seen (gh-52200156701).
  - The program's branch: three small repairs after the kit's whole run 52197657368 (the interface's count, an entry with a spread, a third variable in the feed's check).
- 2026-12-28T02:03Z The line's second check on both processor types: 500 unit tests, clippy and every step but one point green; that point was the check's own picture, repaired. Third check, the program's job and the faults not yet seen are running.
- 2026-12-28T02:19Z The line's check is green on both processor types with both renderers (gh-52206526258, gh-52206538967: 500 unit tests, clippy, 13 steps). In the program's own check one point was red: the answer to a key took more than a second just as the time went on to the next minute, drawn without a graphics card. Being measured.
- 2026-12-28T02:36Z All of the line's faults have been seen red now, each in its own check (build machine). The compositor's whole workflow is green on both processor types (52206958261, 8 of 8 each).
  - The late answer in the program's check was the first motion of its life, whose drawing programs are made then (0.65 s measured without a graphics card, T1046); the check looked one frame too early and now waits for the frame. Being run three times with its faults.
  - In the kit's whole run one check was red, shell-menus.slide: that part is running twelve times on this branch.
- 2026-12-28T02:51Z Hand-in 2, the line, is with the coordinator again: 8124e8141, in kit/t2218-lock-program at 00164398e.
  - Green at that head on both processor types with both renderers: 500 unit tests, clippy, thirteen steps (gh-52210996612, gh-52211037020).
  - Hand-in 3: the program's own check green three times, three faults seen (gh-52210696621). Open: whether shell-menus.slide, red once in the kit's whole run, is red on main too (gh-52210978438, gh-52210986479).
- 2026-12-28T02:56Z shell-menus.slide is red because of this branch, not of main: 12 of 12 runs against 0 of 12 (gh-52210978438, gh-52210986479). The coordinator is told to hold the landing.
  - Likely cause: that check reads lines from the log, and this branch changed how they get there. Being measured.
- 2026-12-28T02:56Z The second hand-in of the line is read and accepted by the coordinator. A fresh reader takes a short second look at the repairs; then it lands by itself.
- 2026-12-28T03:15Z The line: the points of the last reading are in, each with its case; the menus' check finds every line that it reads again.
  - At work: the clean run on both types, the menus' check twelve times, and each point's fault put back.
- 2026-12-28T03:45Z The menus' check with the new bound: 0 of 12 runs red (gh-52215438767), 12 of 12 before it.
  - The points' cases: each is red with its fault put back. One was green for the wrong reason at first, since its probe drew nothing; it draws now, and has 80 frames in a second against 4 with the fault.
  - At work: the kit's and the desktop's whole workflows on both types.
- 2026-12-28T04:11Z The line is green and handed over: the kit's whole workflow 52217478113 and the desktop's 52218725880, on every type.
  - It lands after T2261, which it takes one word from.
  - Next: the pictures of a wake once more, up to the time being back, and then the report on the program.
- 2026-12-28T04:17Z Main with T2261 is merged into the line and into the program's branch.
  - A monitor that left while dark and is kept: the program is told first of a screen that is there, and the sleep and the dark do not wait for the one that is away.
  - The four steps run on both types at 3940d397f (line 35f919a83): gh-52223003473, gh-52223015935. The faults run beside them.
- 2026-12-28T04:26Z The third part, the program, is handed in for reading: 4c90346cc, over the line at ddde57891.
  - The kit's whole run was green at 17d7fcca6; it has not been repeated since main was merged.
  - The line's four steps pass on both types at 35f919a83. Its new unit case did not compile there; the repair is in ddde57891, and the build that lands the line checks it.
  - The pictures are with the coordinator.
- 2026-12-28T04:44Z The third hand-in, the program itself, is read whole and accepted (kit/t2218-lock-program 4c90346cc), with no points.
  - Its pictures match the approved ones, in light and dark; the minute is right after a sleep.
  - The compositor's line to it is in the fiftieth build, whose desktop run is green on both processor types.
  - Next: the program joins the build after that, with a whole run of its own. Then the image's element.
  - Not seen yet: a graphics card, a real sleep on a computer, right-to-left text.
- 2026-12-28T04:52Z The program is accepted at 4c90346cc. It goes on a new branch as one commit once the line is on main.
  - Meanwhile: the text of what the image's element needs, and a command for one look on the test computer, which is being rehearsed in a hosted job.
- 2026-12-28T04:57Z The compositor's side of the line is on main with the fiftieth (fe2995bd9). Nothing starts a lock program yet. Next: the program itself, on a new branch from main, for the build after this one.
- 2026-12-28T04:59Z On main's fiftieth build the program is one signed commit, 1db16fc5e on kit/t2218-lock-program-2.
  - One conflict, a list of exports, both sides kept. Types pass, and the plain Node tests of the program, the command line tool and the languages.
  - gh-52228094152 runs the unit tests, the texts, the interface and the parts lock, shell-feed and several-windows.
- 2026-12-28T05:16Z gh-52228094152 on 1db16fc5e: types, 2,870 unit tests, texts and the interface pass; the parts 163 PASS and 1 FAIL (lock.draws-nothing-when-left-alone: 0 frames, 65 wakes in 4 s, limit 32).
  - The core's list was one field short since main was merged (304, it is 305): written by its command, 64e3173a0.
  - The wakes: this tree and the accepted one are run ten times each in turn, by thread, just after a minute's turn and clear of one.
- 2026-12-28T05:33Z The second rehearsal of the look is as wanted in 8 of 8 (gh-52230378716). The one check that was red counts how often the program wakes while nothing happens; the readings by thread are running.
- 2026-12-28T05:41Z The red line is explained: the language engine's own workers now and then have one burst of about 50 wakes after they were busy, and then rest (20 readings by thread, gh-52230355186 and gh-52230366695: all pass). The program before the join does it too. The check is made to wait for the rest it means; its limit stays.
- 2026-12-28T05:43Z The 65 wakes are the language engine's own threads, not main's join and not a timer of ours: 20 readings by thread, ten on each tree, all pass, with one such burst on each (22 and 66 wakes).
  - The check counts a window over the limit again, twice at most; the limit stays 32, and the line names the threads.
  - One signed commit with it and the core's list: 8681f91ff on kit/t2218-lock-program-3. Being run: the part lock five times on both types, a timer and a returning burst put in (red wanted), and one burst put in (green on the second count wanted).
- 2026-12-28T05:57Z On x86_64 the part lock was red five times of five at lock.a-dot-for-each-letter ([0, 9, 36]): a fault of the check, not of the program.
  - The picture is of the last frame, and a fast machine draws several states before the next one. The check now reads a picture only once the compositor says that no frame is due, in this step and four others of the same shape.
  - cb6032e22 on kit/t2218-lock-program-3; run five times on both types, with one dot too few as the fault.
- 2026-12-28T06:10Z 718c839b7 on kit/t2218-lock-program-4: one signed commit on the fiftieth build, for the next one.
  - The part lock passes five times of five on both types (at cb6032e22, which differs by one comment). One dot too few, a timer and a returning burst are red.
  - A correction to the entry on the wakes: WorkerThread is where the program's own code runs, not the engine's. The burst is mostly the engine's helpers and comes once; what starts it is being traced.
- 2026-12-28T06:14Z The trace (gh-52235963545, four rounds) caught no burst, so what starts one is not shown.
  - In all four a small collection of the language engine ran just after the minute's turn, and one delayed task of the engine woke about 8 s later. In the reading with 66 wakes the same task woke at the same moment, just before the burst.
  - That fits the engine's own work and says nothing against it. The check does not depend on it: it counts every thread, and what comes back is red.
- 2026-12-28T07:14Z On main: 651375f88, after a whole run that I read (18 checks of the part on both processor types). The base's element for it is T2296. What is left is the look on an image.
- 2026-12-28T07:14Z checked: The lock program draws the approved look over the locked desktop: time, person, field with its dots, Caps Lock, the wait that is left, on every display
- 2026-12-28T07:14Z checked: Killed, stopped or missing in the middle of a password: the cover stands, the dots go on, the password still opens
- 2026-12-28T07:14Z checked: No letter of the password ever reaches it, and it has no word for "unlock"; a letter typed while one of its menus is open is in the field
- 2026-12-28T07:14Z checked: What it may say to the compositor is read by both outside readers before it lands
- 2026-12-28T07:14Z blocked: The program is on main (651375f88 and before it, whole run 52242316933). Waiting for an image that has its element (T2296): then one look on the test computer.
- 2026-12-29T18:53Z blocked: The test computer: one look at the lock screen there, beside the approved pictures. The program is on main and in the images.
