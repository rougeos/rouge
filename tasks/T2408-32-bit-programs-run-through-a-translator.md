---
id: T2408
title: 32-bit programs run through a translator of our own, off in every image
status: in-progress
owner: t1954-translator
area: os
created: 2026-12-28
updated: 2027-01-01T18:40Z
blocked: Behind the M1 laptop's needs. Next: a switch for each app, and the repaired translator checked on an image.
parent: T1954
---

## Goal

A small program of our own lets 32-bit programs run on Intel and AMD computers, although our system blocks the old part of Linux that serves them. It takes each request of such a program and asks Linux for the same thing in today's way.

The trial (T1954) showed that it works with small programs, with a starter like the one Steam uses, and with an old kind of Wine. This task builds it properly.

- It is for Intel and AMD computers only.
- It is off in every image. One switch turns it on for a trial.
- It opens nothing: the rule that blocks 32-bit requests stays as it is, for every app.

Not in this task, because they are the owner's to decide: Steam, any account or anybody's terms, switching off the kernel's 32-bit side for the whole system, and anything proposed to Wine.

Decided by lead-coordinator, 2026-12-28T14:51Z, passed on by os-coordinator.

## Done when

- [ ] The coordinator has read half a page on how it is built, started and switched off
- [x] The translator is in a folder of its own, with tests that run in seconds on a hosted runner
- [ ] The four gaps of the trial are closed, or named with what they mean for a program: starting a program from an open file, the size of a controller's events, a lock shared with a program that was killed, the requests still missing
- [ ] The trial in a real Flatpak sandbox on our own image is green with it
- [ ] One switch turns it on for a trial, and a check of every image shows that it is off otherwise

## Log

- 2026-12-28T14:58Z started
- 2026-12-28T14:59Z Half a page on how it is built, started and switched off is with the coordinator. Open: whether only the test image carries it for now, or every image, off.
- 2026-12-28T15:04Z The plan for the first stage is approved by the OS coordinator.
  - The translator goes into the TEST image only, and it is off there too.
  - While the one switch is on, it may cover the whole computer: it is a trial.
  - Two additions: the image check also proves that a 32-bit program is stopped as today while the switch is off, and that nothing of ours is registered.
  - The unit refuses to start on a product image and says so, even if the file was copied there.
- 2026-12-28T15:25Z The trial on our own image confirms the plan as approved: registered once for the computer, the translator works inside every app's sandbox, and no app sees or needs its file.
  - The work on the first version goes on.
- 2026-12-28T15:56Z The translator's code compiles and runs: loader, memory, files and signals. In an emulated computer three test programs run twice, by the kernel itself and through the translator under the filter, and show the same in all 296 lines.
  - Still to compare: threads, starting programs, sockets, queues, clocks, controllers. Nothing is pushed yet.
- 2026-12-28T16:48Z First commit, on this machine only: the coordinator reads it before a push.
  - All 16 test programs show the same natively and through the translator, among them one that gives senseless values to every number the kernel knows.
  - Structures, numbers and the kernel's own questions about who calls are checked against the source of the image's kernel. Python's own tests for processes, signals and memory pass as well.
  - Tried in an emulated computer so far; a real processor comes with the hosted job.
- 2026-12-28T16:49Z Correction to the entry before: the program with senseless values tries 278 of the 443 numbers that the kernel knows, not every one.
  - The other 165 are left out on purpose, each group with its reason in the test: they end the program, change the whole computer, are refused by the translator, or answer something else each time. For 36 of those tried, only that they fail is compared, not with which error.
  - Python's own tests ran on a build from earlier today. The files for signals, memory, waiting, file locks and time end the same on both sides; one test on timers failed natively and passed translated. The one for starting programs passed translated, and ran out of time natively. The one for sockets gave no result.
- 2026-12-28T16:53Z Pushed after the coordinator's reading: 23be4a7e1, then 8390e070f, which starts the translator's own job on a hosted machine.
  - The second one repairs a fault that Python's own tests found: a program started without its standard input found its own file open in that place. A test for it now fails on the version before and passes on this one.
- 2026-12-28T16:53Z Why about 9,800 lines and not 4,500: the guess counted the crossings and the translating, and left out the tables (requests, numbers, structures: about 1,800 lines), and it put signals, sockets, devices and starting programs far too low. About 7,900 lines are code; the rest is comments, blank lines and tests.
  - If only games' launchers mattered, I estimate that about 1,000 lines could go: message queues, controllers and their shaking, sending and receiving many messages at once, setting the clock. That is a guess by reading, not tried, and games need the controllers.
- 2026-12-28T16:54Z The job on a real processor is run 52341429830 (translate-32, at 8390e070f). No image run was started by the push.
- 2026-12-28T17:02Z Two hosted runs failed before any program was compared.
  - Run 52341429830: my job asked for a package of kernel modules that does not exist for that machine's kernel. The modules are there without it.
  - Run 52341878433: a check of our own, on places where the kernel asks whether a 32-bit program calls. It found six that my list lacked, because my copy of the kernel's source was not whole. All six belong to devices that the translator refuses, so its code did not change. The structures and numbers passed against the whole source.
  - The next run is under way at 8fc37f852.
- 2026-12-28T17:15Z A fault found and repaired: nine everyday options of IPv6 sockets were refused, among them the traffic class and address preference. A range of numbers in our table was too wide.
  - Python's own socket tests found it, run class by class with a time limit. A new test program now tries every option by its number: 1,537 lines, the same natively and translated.
  - All 17 programs are the same on the emulated machine with the repair. The socket tests are not at their end yet.
  - Hosted runs 52343108813 and 52343763170 were red as well: an example in a comment that was taken for a test, then a test program that Ubuntu's compiler refused. No program has been compared on a real processor yet. The next run is under way.
- 2026-12-28T17:31Z Run 52345478211, the first that compared programs on a real processor, found a serious fault: 15 of 17 programs crashed at their start. The two without libraries were the same.
  - The cause was ours, not the processor's. Of a program's last page of data we cleared only what its file asks for; the kernel clears all of it, and Ubuntu's loader relies on that. On my emulated machine, with Debian's loader, it did not show.
  - Repaired, with a new test program that fails without the repair. All 18 programs are now the same on the emulated machine, with Debian's loader and with Ubuntu's. The next run on the real processor is under way.
- 2026-12-28T17:51Z Run 52350763807 at 607fd6991 is green, on a real processor: all 18 test programs show the same as when the kernel runs them, and refused requests are as expected. No device was missing on that machine.
  - What a request costs there, by the kernel and through the translator: the least request 157 and 183 ns, reading 4 KB of a file 335 and 333 ns, the clock 32 and 102 ns.
  - Six runs before it were red. Two of them led to faults of the translator that my emulated machine had not shown or had not been asked about; both are repaired and have a test.
  - A free 32-bit launcher (itch 23.6.3, MIT, a Chromium program of 2018) starts through the translator on the emulated machine and shows its first screen. The picture is the same as natively, byte for byte. Without a network and without an account, so nothing behind that screen was tried. Its start had found a third fault, in how a program finds its own file; repaired, with a test.
  - Next: how fast the launcher is on a real processor, then a 32-bit program under Wine.
- 2026-12-28T17:51Z On a real processor all 18 test programs behave the same through the translator as natively (52350763807). Three faults of ours were found on the way and repaired, each with a test.
  - A whole 32-bit launcher for games (itch, free software) starts through it and shows its first screen, the same picture as natively. That was without a network or an account, and says nothing about speed yet.
  - Next: speed, a 32-bit program under Wine, then a page for the owner.
- 2026-12-28T17:55Z Python's socket tests once more, on the build with the repair, only what had differed or had no result: seven classes have the same result on both sides now, 74 tests that pass. Every test of the kind UDP-Lite fails on both sides.
  - A program that runs out of time now counts as 'no result' in our comparison, by its name and in the last line, and the run is red.
  - The trial of speed is under way: run 52352284556, on a branch of its own that is never merged.
- 2026-12-28T18:24Z Speed on a hosted machine (run 52353393080, AMD, five rounds in turn, medians, by the kernel and translated):
  - the free launcher shows its first screen after 2.14 and 2.23 s; a key stands on the screen after 15 ms on both sides.
  - Work inside a program costs nothing measurable in Chromium (calculating, laying out pages, drawing). Work that asks the kernel much is 1.1 to 1.3 times as long, starting 500 small programs 1.6 times.
  - Two flaws of the trial, not of the translator: one native round showed no launcher and was counted as a time, and Wine did not start on either side, yet the run was green. Both now make it red; it runs again with twelve rounds.
- 2026-12-28T18:50Z A fault of the translator, found by starting Wine 10 on a hosted machine: Wine ended at its start.
  - It reads the register for its thread's data and hands the number back to the kernel. Through the translator the register holds another number, and we refused it.
  - Repaired in 95654b9a5: the number means the segment the register holds. The three segments have a file of their own with tests; the test program failed with the old build and is the same now, as are all 18 in the emulated machine. The hosted run and Wine itself are under way.
  - The launcher showed nothing on 2 of 17 later starts on each side, never on a first one. The trial had ended it by force before; now it ends it in order.
- 2026-12-28T19:08Z The launcher's first screen takes as long through the translator as without it (2.2 s and 2.1 s), with the same memory.
  - Work that starts very many small programs is slower: 0.47 s against 0.29 s for 500 of them.
  - Wine sets itself up through the translator, after a repair (95654b9a5). A free game is the last trial, then a page for the owner.
- 2026-12-28T19:19Z The last trial (run 52365191626, hosted, red because two of its measurements had no result):
  - A free game, OpenTTD, opens its main menu through the translator as a 32-bit Linux program and as a 32-bit Windows program under Wine: 0.30 s against 0.28 s, and 0.62 s against 0.51 s. The processor works 1.2 and 1.3 times as much there.
  - WordPad under Wine opens with the same picture on both sides. The launcher's Windows version opens an empty window on both sides, so it does not count as working.
  - The launcher shows nothing in 7 of 40 starts natively and in 5 of 40 translated. It is not the translator's fault, and the cause is not known.
  - Without a result: the game's calculating run was over in 0.6 s on both sides, too short to compare. The time of a key in WordPad was measured beside its window and is not used.
  - The page for the owner's decision is written and is with the coordinator. The branch is merged with main; nothing is in an image.
- 2026-12-28T19:24Z blocked: The trial is done. The owner's answer on T1954 says whether it goes on.
- 2026-12-29T11:19Z The owner, 2026-12-29, on this work (T2548, point 2): "Trial seems promising, so let's go full steam ahead."
  - The work goes on: the image's part, the one switch, the check that it is off, and both outside reviews. It stays off in every image.
  - Steam itself is not part of it and stays the owner's question (T1954).
- 2026-12-29T11:20Z started
- 2026-12-29T11:57Z The translator's place in the test image is written on a local branch: its element, the one switch (a unit that nothing starts), a check that it is off in every built image, and the image test G40. In an emulated computer the switch works as planned; no image run yet.
- 2026-12-29T12:21Z That piece is committed on a local branch and waits for the coordinator's reading. Not yet shown: the element built by the build system, and G40 on an image.
- 2026-12-29T12:24Z The step that puts the translator into the test image is written and read: it is off there until somebody starts its one switch, no other image has it, and a check fails the build if anything would switch it on. Its image test goes from off to on and back.
  - It is not built in an image yet. Both outside readers now read the translator, in three parts.
- 2026-12-29T12:32Z The first of the outside readings is in, on signals, saved processor state and threads: 18 points. None concerns what a sandbox allows; several could make an old game misbehave without a word. An agent checks each against the kernel's own source and repairs what is right, with a small program that has to give the same result with and without the translator.
- 2026-12-29T12:37Z Repairing the first part of the outside reading: signals, segments, processor state
- 2026-12-29T12:49Z Repairing the second part of the outside reading: memory, files and directories
- 2026-12-29T12:49Z Outside reading, third part: an agent judges the points on controllers, sockets, queues and clocks against the kernel's source and repairs what is right.
- 2026-12-29T12:49Z All three parts have been read by the first outside reader, two of three by the second. They found many places where the translator answers differently from the kernel: with memory, folders, game controllers and sockets. Three agents check each point and repair what is right, each with a small program that must give the same result both ways.
  - Until that is done, it stays switched off, in the test image only.
- 2026-12-29T12:56Z The second outside reader has read all three parts as well. Many points are the same in both readings, which makes them the ones to repair first. Neither found anything that would let a program out of its sandbox.
- 2026-12-29T13:19Z Outside reading, third part: the points on controllers and on sockets are repaired on a branch, each with a small program that gives the same result with and without the translator. The points on old queues, waiting and processes are left for the next piece.
- 2026-12-29T13:21Z The memory, file and folder points of the second part of the reading are repaired on a branch, each with a test; the programs show the same natively and translated on a hosted runner. The rest of that part is next.
- 2026-12-29T13:23Z Controllers and messages between programs are repaired after the two outside readings, with every test program giving the same result from the kernel and through the translator on an Intel runner.
  - Signals, and memory with files, are still being repaired by two other agents. Then the three come together.
- 2026-12-29T13:23Z First eight review points of part 1 repaired on base/translate-signals (4816546239): every test program behaves the same natively and translated on a hosted runner, the new one failed before the repairs. Coordinator to read.
- 2026-12-29T13:25Z started
- 2026-12-29T13:26Z Signals and a thread's own memory area are repaired too. Both halves are joined and are being tested together; a program that starts with certain signals held back comes next.
- 2026-12-29T13:40Z All points the two outside readers found about memory, files, signals, controllers and messages are judged; the wrong ones are named, the right and important ones repaired. The three parts are being joined and tested together.
- 2026-12-29T13:53Z The branches for signals, devices, and memory and files are one now (base/translate-joint, 9f9ee58fda). The whole check, refusals included, is green on a hosted x86_64 runner.
- 2026-12-29T13:54Z Review points repaired there for what a new program inherits, waits with their own signal set, the processor flags and the quota answer; each new program behaved differently before.
- 2026-12-29T13:54Z Read and in the twenty-eighth joint branch, off in every image as before: 29 test programs do the same through the translator as without it. A program that starts with certain signals held back runs now.
  - Left: old kinds of message queues, one graphics request of virtual machines, and a trial inside an app's sandbox on an image.
- 2026-12-29T13:54Z started
- 2026-12-29T14:45Z Translator: review points on queues, semaphores, shared memory, a graphics request, waiting for files and six smaller ones repaired on base/translate-queues, each seen failing first; still off in every image.
- 2026-12-29T14:58Z All points of both outside readers on the translator are judged and, where they were right, repaired; each repair failed first against the kernel's own way. Two rare cases stay: more than 1,024 threads with lock lists at once, and one overflow without a test of its own.
  - Next: a 32-bit program in an app's sandbox on image 28. It stays off in every image.
- 2026-12-29T17:03Z Started the trial inside a Flatpak sandbox on a built test image.
- 2026-12-29T18:39Z In a signed-in person's Flatpak app on a built test image, a 32-bit program is stopped with the switch off and runs with it on. The test programs are being compared there now.
- 2026-12-29T18:57Z Trial in a Flatpak sandbox on the test image: 32-bit programs are stopped with the switch off; with it on, the plain, threaded, program-starting, shared-memory and signal programs work.
  - One gap: very old programs that run code from their own data cannot do so inside a sandbox. No display program was tried.
- 2026-12-29T18:58Z Tried in a real app sandbox on our own image: with the switch off every 32-bit program is ended, with it on 20 of 34 test programs behave as on the kernel itself.
  - The largest gap: very old programs that run code from their data. The sandbox refuses the kernel's mode for that, so the translator does it itself; being built.
  - Then a real window by a 32-bit program. The translator stays off in every image.
- 2026-12-29T18:59Z Going on with the old-program gap, the unsteady test programs and a real window.
- 2026-12-29T19:04Z The gap of old programs that run code from their data is closed in the translator. A hosted run checks it, and another builds a small 32-bit program with a window.
- 2026-12-29T19:26Z Old programs: all 30 test programs and the 6 built with a loader match natively and translated on a hosted runner. 200 runs each of three unsteady ones: only the terminal test varied, natively too, and now waits.
- 2026-12-29T19:43Z On the built test image, in an app's sandbox, 24 of 34 test programs now behave as on the kernel, up from 20; the old programs that run code from their data match. The window's trial is running.
- 2026-12-29T19:57Z The window of a 32-bit program is not seen yet: a fault of the trial's script, corrected, and it runs again. One test program still ends now and then on the built image when translated; cause not found.
- 2026-12-29T19:57Z Coordinator: old 32-bit programs run now, and 24 of 34 test programs behave in an app's sandbox as they do natively (20 before). The translator stays off everywhere.
  - Next: a 32-bit window seen on a picture (gh-52601663418 runs).
  - Then the test program that still crashes now and then, whose cause is not known.
  - Real programs come after both.
- 2026-12-29T20:16Z A 32-bit program's window starts and draws in an app's sandbox; the picture did not show it because other windows lay over it, which the trial now clears. The test program's crash has a likely cause and a repair, being checked on a built image.
- 2026-12-29T21:18Z On a built test image a 32-bit program's window is now seen on the screen, and the test program that ended now and then no longer does: a fault of the translator with many signals in a row is repaired. The coordinator reads it next. It stays off in every image.
- 2026-12-29T21:23Z checked: The translator is in a folder of its own, with tests that run in seconds on a hosted runner
- 2026-12-29T21:23Z Coordinator: read to its end and accepted for image 31. A 32-bit program shows its window on our desktop, in an app's sandbox (picture looked at). A program that is sent many signals in a row no longer ends the translator.
  - 25 of 34 test programs do in the sandbox what they do without it; most of the others differ because of the sandbox itself.
  - It stays off in every image. Real programs are next: an old Windows program under Wine first.
- 2026-12-29T21:24Z Real programs: started. Free 32-bit command-line tools first, then 32-bit Windows programs under Wine from Flathub, on branch base/translate-real.
- 2026-12-29T21:39Z Two hosted trials are running: command-line programs natively and translated, and Wine from Flathub on the test image.
- 2026-12-29T21:50Z Command-line programs, on a hosted runner: shell, xz, zstd, pigz, lame, ffmpeg, interpreter and Perl give the same bytes translated as natively; 6,878 interpreter tests differ only in two skips. Wine run repeated after a fault of the trial script.
- 2026-12-29T22:23Z A 32-bit Windows program runs under Flathub's Wine (stable-25.08) in the app sandbox on the test image: console programs give the same bytes as natively, and Notepad, winecfg and the 7-Zip file manager show their windows.
- 2026-12-29T22:41Z Programs in the app sandbox on the test image: same bytes as natively for all eight command-line cases. Notepad++ does not start under Wine; looking into it with a native control.
- 2026-12-29T22:52Z Notepad++ finding: it fails only translated (the same Wine draws it natively on the same computer): Wine's display driver is unloaded again in that process. Tracing the requests.
- 2026-12-29T23:17Z Flathub's default Wine (branch stable, its newer way) does not run a 32-bit Windows program on the image, with or without the translator: its 64-bit process makes one old 32-bit request, which the sandbox ends. The branch stable-25.08 works.
- 2026-12-29T23:43Z Real programs: the window program that started and failed only translated was a translator fault (room between a program's far-apart parts was not left free). Repaired on base/translate-real, test seen red first; unit and comparison tests, fmt, clippy green. Confirming with a window on the TEST image.
- 2026-12-29T23:49Z Real programs done on base/translate-real: command-line tools give the same bytes translated; 32-bit Wine (stable-25.08) shows its windows, Notepad++ too after the repair; Wine's default branch does not start a 32-bit program (the sandbox's filter, not the translator). README has the table. For the coordinator to review.
- 2026-12-29T23:50Z Real 32-bit programs run in an app's sandbox on the test image, read and accepted for image 31.
  - Command-line tools of Debian give the same output byte for byte, at most a little slower. 7,692 of Python's own tests fail in the same five files with and without the translator.
  - Under Wine's stable branch Notepad, Notepad++, 7-Zip and the settings window open and draw. Work there takes up to 2.5 times as long.
  - Wine's default branch does not start a 32-bit program yet: its 64-bit part makes a 32-bit request by itself, which the sandbox ends.
- 2026-12-30T03:25Z The owner chose to carry on (D568, 2026-12-29). The translator is in image 31, switched off.
- 2027-01-01T18:40Z The line above is out of date: the owner answered T1954 on 2026-12-29 (carry on, D568). What is left here: the switch for each app, and the trial on an image with the repaired translator, before Steam is tried (T2701).
- 2027-01-01T18:40Z blocked: Behind the M1 laptop's needs. Next: a switch for each app, and the repaired translator checked on an image.
