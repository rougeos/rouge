---
id: T2487
title: Desktop: the question when memory runs out
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T07:44Z
parent: T1485
---

## Goal

When memory runs out, the system pauses the apps, and a question of the desktop says so and asks what to end (D173, D197).

This is the question itself: its look, its words and its program. The compositor's half, and what it tells the program, is T1485.

What it says:

- that the computer has run out of memory, and that nothing is lost: everything stands still until the person chooses;
- each app and environment by its name, with its icon, its number of windows and its memory, the largest first;
- what another person has open as one line, with no name of an app;
- End for one of them, and Go On.

It never answers by itself. An app with unsaved work may lose it by End, and the question says that before it is pressed.

While the screen is locked there is no list and no End.

It has to be on the screen before the memory is gone, so its program and its surface are made at the start of the session and take little.

First a canvas entry over made-up apps, in light and dark: two apps, twelve apps, another person's line, a long name, an app that is just being ended, and too little freed so that more has to be ended. It is shown to the owner when their inbox has room; a first version may ship before that.

## Done when

- [x] The canvas entry shows every case of the goal, in light and dark
- [x] The program shows the question over a stand-in for the compositor's lines; End and Go On each need a press of the person's
- [x] It works with the keyboard alone and says itself to a screen reader
- [x] Its memory at rest is measured, and its surface is there before the pause
- [ ] The owner has seen it

## Log

- 2026-12-28T22:16Z started
- 2026-12-28T22:22Z The first version of the question is written, with its canvas entry (Desktop/Questions, Out of memory): kit/t2487-memory-question 0d583b39af. It is being drawn in light and dark in a hosted job; nobody has looked at it yet.
  - Its title is Your Computer Is Out of Memory. Each app has its icon, its windows, its memory and Force Quit, the word the dock and the task manager use for an end without saving. Resume is the one button at the foot.
  - It says before anything is pressed that what is not saved in an app is lost by it.
  - The focus starts at Resume, not at the first Force Quit: somebody who types on as it comes up would press that one with Space.
  - Cases in the entry: two apps, twelve, someone else too, only someone else, a long name, one that is quitting, not enough yet.
  - The lines between the compositor and the question are agreed with t2411-drag-stop.
  - Proposed to the coordinator, with figures: a part of the desktop's program, with a surface as large as the question.
- 2026-12-28T22:22Z The question is a part of the desktop's own program, not a program of its own: a program of ours takes about 250 MB with software drawing before it shows anything, a part takes its code and one surface as large as the question.
  - The compositor draws the dimming under it.
- 2026-12-28T22:29Z Looked at the first pictures (gh-52398121266, light and dark, seven cases): the icons, windows, memory and buttons line up, a long name wraps, one that is quitting keeps its place.
  - The program is written too, as a part of the desktop's one program, as the coordinator agreed (kit/t2487-memory-question db68f53777).
  - Its surface is there from the start, clear, 672 by 640 points, and never changes its size. A longer list than about five apps scrolls; the title and Resume stay.
  - The units of one app are one row and one order. After an end it says whether that was enough.
  - Its check stands in for the compositor's lines and is running for the first time, with six faults put back one by one (gh-52399279027). No result yet.
  - Asked t2411-drag-stop: the surface in the middle of the screen, and the dimming under it.
- 2026-12-28T22:38Z The canvas entry now shows the real size of the question's surface (gh-52399419529, light and dark, eight cases, 0 failed): with twelve apps the list scrolls between the title and Resume. Looked at: twelve, light, and the case where there is room again, dark.
  - The texts are in the seven languages, as drafts nobody who speaks them has read (kit/t2487-memory-question c2d9014677).
  - Running: the question's check with its faults, and the desktop's memory at rest with and without the question.
- 2026-12-28T22:45Z The first run of the question's check judged nothing (gh-52399279027): the desktop's bundle is not built while a text has no translation, and they came later. Started again on 6adda2ccf9 (gh-52401796213).
  - New on the branch: an order names only as many units as fit the 512 bytes of a line, since the compositor hears no more of a program that says a longer one. Tested with the fault.
  - Two branches on top of it:
  - kit/t2487-switch-on a2c55926ac: the line in the desktop's piece file and in launcher.bst, only for a build with T1485's compositor, and a check of the whole way over that task's stand-in guard.
  - kit/t2487-trial-1485 a8091940bf: both with T1485's e07d4f89ab, to try them together. Not run yet.
- 2026-12-28T22:48Z Measured: what the question costs the desktop's program at rest, before anything is paused (gh-52400773444, c2d9014677; x86_64, drawn in software, under sway and not our compositor; twice three starts each, with the part and without it, medians).
  - On a 1920 by 1080 screen its share of memory (Pss) is 2.6 and 2.9 MB more, of about 261 MB.
  - On a 3840 by 2160 screen at scale 2 it is 6.5 and 8.5 MB more, of about 269 MB.
  - Nearly all of it is the surface's picture. What only the program itself has grows by about 1 MB (98.7 MB against 97.1 and 97.5 at the first size).
  - The picture is shared with the compositor and Pss counts only the program's part of it, so the whole session pays more than these figures, by at most the same again.
  - Not measured: a computer with a graphics card, where the driver keeps the pictures.
  - Running: the check with its faults (gh-52401796213) and the trial with T1485's compositor (gh-52402378750).
- 2026-12-28T23:13Z The program's own check ran for the first time (gh-52401796213, 6adda2ccf9): the question behaves, and seven of its lines were red because of the check itself.
  - Seen right: the surface is there before it is needed; the focus is at Resume; Space, Return and Escape go on; nothing behind the lock; the keyboard goes back; the next program draws the question again and orders nothing.
  - Red by my own fault: the check looked for rows and buttons by ids and names that they do not have, and its job had not built the helper that lists the apps, so they stood there by their ids. Repaired in a9617bfb02, runs again as gh-52406179179 with seven faults.
  - The joint trial with the compositor's branch (gh-52402378750): the compositor's own 634 tests pass, but the desktop was not up within its time in three of three starts where the surface is named to the compositor. What is missing is being measured (gh-52406031963).
- 2026-12-28T23:20Z The compositor will end a question that no longer draws (t2411-drag-stop, T1485's follow-up: 20 s without an answer). The program's half is in afc17f15ba: it says that the picture of each numbered state is there, also of one that the next has overtaken, so that a slow program is not taken for a hanging one. The feed's test was seen red with the number not read; not run with a compositor that asks yet.
  - Open, for later on the test PC with the guard's own trial (kit-coordinator): how long one draw takes on a computer that is really short of memory.
- 2026-12-28T23:29Z Why the desktop did not come up with the compositor's branch (gh-52406031963): the menu bar and the dock came, the launcher never did. It is made once the program's first commit is on the screen on every surface that it changed; the question's surface was one of them, and the compositor shows nothing of it before there is a question.
  - Repaired in 9f1cddffb1: the surface is made after the program's first frame, as the launcher's is. Being run with the compositor's branch as gh-52408635401, with this fault put back among others.
- 2026-12-28T23:29Z The cause of the start that failed is found: the launcher waited for the first picture of every surface, and the question's surface was left out of the picture until there is a question. Repaired in the program; a green start on both processors is still to come.
- 2026-12-28T23:32Z Correction: the launcher was not lost by that fault, it was not made beforehand. At its key the program makes it then, as the code reads (not tried): a slow first opening.
  - kit-coordinator asked that no other surface can do the same: the launcher waits now until the compositor has the program's first pictures, shown or not (47ffacb8e0), with a check of its own on the switch-on branch (24108bcf70). Neither has run yet.
- 2026-12-28T23:39Z The program's own check with seven faults (gh-52406179179, x86_64, a9617bfb02): 16 of 18 lines pass, the apps stand there by their names, and the pictures of the running question are right (two apps, and twelve that scroll).
  - Two lines were red:
  - Force Quit by the pointer: the check pressed 28 points too high, as it did not count the menu bar. Repaired in the check.
  - What a screen reader itself asks of a button ended nothing, as it should, but the sentence that says which key does it was never spoken. A real fault, of the framework: a dialog is drawn in a layer of its own, and the request did not reach the element around it. Repaired in 0d9a897edd.
  - Five of the seven faults were seen red for their reason. The other two (an order for the first unit only, a second press on one that ends) could not show, as the press missed: they run again.
  - Now running: gh-52410129870 (arm64, 0d9a897edd), with the launcher's own part and the time until it is ready, before and after.
- 2026-12-28T23:55Z The whole way with the compositor's branch, x86_64 (gh-52408635401, 3c67fb2851): all nine lines of the guarded check pass, so the desktop comes up, nothing is dimmed without the question, a press at once orders nothing, Force Quit ends both units of the app, the lock and a new program are right, and a question that only stands is not ended by the rule for hanging programs. With the program silent about its pictures it is ended, as the rule wants.
  - Not settled yet:
  - The fault 'keyboard before the picture' was not seen: the check read one picture before it took the next, too slow for a short bare frame. Repaired, and with it the time until the question is seen, whose 1.25 s are mostly the check's own reading.
  - In the run with 'an order for the first unit only' the compositor's connection to the stand-in guard broke before that fault could matter. The cause is not known; the next job runs the check six times as it is and keeps the compositor's log.
  - The program's own check there has the same two red lines as before, both repaired since.
- 2026-12-29T00:07Z gh-52410129870 (0d9a897edd, arm64): launcher.py 0 failures, memory.py 0 failures (19 lines), the tree's tests pass, four faults red for their reason.
  - Ready after the start, medians of 12: before this change bar and launcher at 1959 ms; now bar at 1585, launcher at 1614.5. Why the program before is slower there is not explained.
  - One line of the permission question's check is red there: questions.stands-again-with-the-next-program, the press 0.8 s after the card stood again was no answer. Not known yet whether it comes from this change; a job repeats it with both programs.
  - The "guard's line that was closed" of gh-52408635401 was misread: it was the stand-in guard answering a second order that the fault (first unit only) never sends. Repeated with the stand-in alone. Nothing is wrong in the compositor there.
- 2026-12-29T00:25Z gh-52412272665 (0d9a897edd, x86_64): launcher.py and memory.py 0 failures; questions.stands-again-with-the-next-program red, as on arm64, so it is this change's.
  - Cause, by the code: where the compositor does not know the surface's name it is an ordinary one above everything. One that lets the pointer through hides the other surfaces of its layer from a press (Comp::surface_under), and after a new start of the program it lies over a permission question that stands. gh-52416559665 measures it.
  - Ready after the start, medians of 12, before and now: x86_64 1828.5 and 1800 ms.
- 2026-12-29T00:28Z kit/t2487-press-through 3ff3fc210c (compositor alone, on kit/joint-68 3439876bad): a surface that lets the pointer through leaves the press to the next one of its layer. Four lines in the compositor's own check. Not run yet.
  - By kit-coordinator's word this joins by itself once green, and the question's two branches only together: in the 68th if handed in by 07:30Z, else in the 69th.
  - Merged into kit/t2487-memory-question (2e9162bfd5) and kit/t2487-switch-on (2cf1c2a513).
- 2026-12-29T00:36Z gh-52413763160 (trial 6edc76f3ce with T1485 at 0c5e22a314, arm64): the start and all of memoryGuarded.py green six times of six; memory.py 0 failures.
  - The question is in the first picture with a dimmed screen, 21 to 52 ms after the guard's word (30 rounds).
  - All five faults are seen, also "the keyboard before the picture", red for the first time (nine dimmed pictures with no question) now that the pictures are taken first and read after.
  - "An order for the first unit only" stops the check instead of a red line: the stand-in guard answers an order that does not come.
- 2026-12-29T00:43Z gh-52416559665 (arm64): after the desktop's program ended, the first press on a question that stands counts 25 of 25 times with the program before this change, 0 of 25 with it.
  - The cause written here before is wrong: the press reaches the question, and the compositor says that it began too soon. So the question's picture comes late.
  - The guess now, to be measured: the launcher's slow first picture is drawn before the question's, since it is made sooner.
  - kit/t2487-press-through is right for itself and does not repair this.
- 2026-12-29T00:44Z The base of kit/t2487-memory-question is kit/joint-68 at 433bd1eff7, merged with 3624b6a4bb. 3439876bad, named here before, is the base of kit/t2487-press-through alone.
- 2026-12-29T00:54Z gh-52418290260 (kit/t2487-press-through 3ff3fc210c, arm64): 632 unit tests and 46 steps pass, both renderers. Its faults did not run (a mistake in the job), so the new lines are not seen red yet.
- 2026-12-29T00:59Z gh-52419007766 (kit/t2487-press-through 3ff3fc210c, x86_64): 632 unit tests and 46 steps pass, both renderers. The faults run by themselves in gh-52421335556 (arm64).
- 2026-12-29T01:11Z gh-52420657796 (arm64, four programs, 11 rounds each): the permission question is on the screen as soon as before. After the program ended 413 ms before this change and 416 with it, standing at the start 1612 and 1606 ms.
  - So the launcher's new wait delays nothing, and the red line has another cause. By the log's times it was the second press that "began too soon"; the first did not reach the question. gh-52423016862 tries the same program over the compositor with and without kit/t2487-press-through.
- 2026-12-29T01:12Z gh-52421335556 (3ff3fc210c, arm64): the faults of kit/t2487-press-through. With the old rule back, both lines of the question's step are red; with a surface that is away reached, the dock's is.
  - The launcher's line stayed green with the old rule: its panel lay over the see-through surface. Written anew in af4d85b992 (that check alone); gh-52423125454 runs it.
  - Settled by gh-52420657796: the launcher made at the hand-over (47ffacb8e0) delays no question, so no other wait is to be built for it (kit-coordinator).
- 2026-12-29T01:26Z gh-52423125454 (kit/t2487-press-through af4d85b992, x86_64): the three steps green on both renderers; with the old rule back the launcher's new line is red too. Handed in to be joined by itself.
- 2026-12-29T01:27Z Both branches stand on kit/joint-68 1a34907251, which has T1485's compositor: kit/t2487-memory-question 702d8adea5, kit/t2487-switch-on b7b2162448.
  - Conflicts with T741 (the launcher's list of shortcuts), T2431 (the key to what waits: the feed, bannerSurface, the piece file, seven translations) are resolved by keeping both sides. Types pass; the plain Node tests of the feed, the questions and the piece file pass.
  - gh-52425243573 runs the whole way on x86_64: the start six times, the launcher's, the memory question's and the permission question's checks, five faults.
- 2026-12-29T01:28Z gh-52423016862 (2e9162bfd5, arm64): the red line's cause is seen. After the desktop's program ended, the first press on Allow counts 10 of 10 times over the compositor with kit/t2487-press-through, 0 of 10 without it.
  - The memory question's surface is made after the permission question and lies over it; without the fix the press goes past the question.
  - questions.py, launcher.py and memory.py have 0 failures there. The whole way runs on b7b2162448 on both processors: gh-52425243573 (x86_64) and gh-52425346857 (arm64).
- 2026-12-29T02:05Z The whole way on x86_64 (gh-52425243573, `kit/t2487-switch-on` at b7b2162448): everything of this task is green.
  - memory-guarded green 6 of 6, memory-question and launcher 0 failures, the question on the screen 25 to 52 ms after the guard's word; all five faults seen.
  - The job ended red by two lines of the permission question's check, which count the calls of the bar's recording sign (T110). They are red on the joint branch it was built on, and repaired on it since.
  - On the joint branch as it is now there is one conflict, in the feed's test; the merge passes types and the plain tests, and its four parts run now (trial branch `kit/t2487-trial-68-now`).
- 2026-12-29T02:05Z checked: The canvas entry shows every case of the goal, in light and dark
- 2026-12-29T02:05Z checked: The program shows the question over a stand-in for the compositor's lines; End and Go On each need a press of the person's
- 2026-12-29T02:05Z checked: Its memory at rest is measured, and its surface is there before the pause
- 2026-12-29T02:20Z The whole way on arm64 (gh-52425346857, the same commit): as on x86_64. Everything of this task is green, memory-guarded 6 of 6, all five faults seen; the question on the screen 21 to 53 ms after the guard's word.
  - Red by the same two lines of the permission question's check, which are T110's calls and are repaired on the joint branch.
  - Both branches are handed in for the 68th.
- 2026-12-29T02:22Z In the desktop's 68th build (kit/joint-68 6d2af595c9): the question and what switches it on, green on both processors. The question is on the screen 21 to 53 ms after the guard's word in the check.
- 2026-12-29T02:22Z Both branches are joined in kit/joint-68 (33659f6c09), for the desktop's 68th build. Going: the four parts on the trial merge (gh-52430258917) and the question with a screen reader.
- 2026-12-29T02:31Z The four parts on the trial merge are green (gh-52430258917, x86_64): memory-guarded twice, memory-question, launcher and all of the permission question's check, 0 failures. The two lines that were red by T110's calls are green with this in. Not run on arm64 with the merge.
- 2026-12-29T02:33Z On the merged tree, x86_64 (gh-52430258917, trial branch): the question with the memory guard twice, its own check, the launcher's and the whole of the permission question's check, 0 failures.
- 2026-12-29T02:33Z Heard with Orca 50.3 (gh-52432336565, x86_64; from its own log). As the question comes it says the title, the words and Resume; Tab says each Force Quit with its app; an order that was not taken is said.
  - Two gaps, to be repaired for the 69th: after a Force Quit nothing is said of what follows (quitting, not enough, room again), and at a row's button nothing is said of the app's memory and windows.
- 2026-12-29T02:33Z Heard with a screen reader on x86_64 (gh-52432336565): the question, each app's button and Resume are read, and an order that was not taken is said. Two gaps, repaired for the 69th: nothing is said after a Force Quit, and an app's button does not say how much memory it holds.
- 2026-12-29T02:41Z A fault of this task in the 68th, found and repaired before its whole run: the dialog's scrim named left and right where the library's rule asks for start and end, so one of the library's plain tests was red. The repair (one class, the same place) is joined, e05f1e9e4f.
  - Learned: the library's plain tests are run before a hand-in, not only the behavior parts.
- 2026-12-29T02:41Z Both gaps for a screen reader are written, on `kit/t2487-next` for the 69th.
  - A status says which app is quitting, and then whether that was enough or there is room again. A Force Quit has its app's windows and memory as its description.
  - Found on the way: a Force Quit that had the keyboard's focus and was disabled left the focus nowhere; it goes to Resume now.
  - Running on both processors, with four faults and with Orca. Not seen yet.
- 2026-12-29T03:04Z Told by the coordinator: a line of the dock's check is red since this task's change of when the launcher is made (30dc9b5cc0). With a dock that hides, the launcher is made ahead now, as it always was with one that stays; the check counted on the old order. T2524 repairs the check for the 69th.
  - Learned: a change to when the launcher is made runs the dock's part too. I had run the launcher's, the questions' and the memory question's.
- 2026-12-29T03:10Z checked: It works with the keyboard alone and says itself to a screen reader
- 2026-12-29T03:10Z Both gaps are closed, seen on arm64 (gh-52434966880): Orca says which app is quitting and what came of it, and each Force Quit says its app's windows and memory. Three new lines of the check, each red with its fault. Handed in for the 69th (`kit/t2487-next` f665cc3922); x86_64 still runs.
  - Correction of an entry above: the focus of a Force Quit that was disabled did not go nowhere. As the fault shows, it went on to the next app's Force Quit once the app had gone, so a second Space would have ended that one too. It goes to Resume now.
- 2026-12-29T03:14Z Read by t2315-between-people with two people signed in in mind, with a trial on kit/t2487-next (gh-52437517234): right but for one older fault. A Force Quit that is refused after the row said Quitting ends with "There is room again" or "That was not enough", and "That did not work" is not shown. The cause and a repair are with t2200-system-menu.
- 2026-12-29T03:19Z Found by t2315-between-people: a Force Quit that the guard refuses after the row says Quitting ended with "That was not enough" or "There is room again", though nothing had ended, and the refusal was not shown.
  - Repaired (`kit/t2487-next` b396b6e3bb): what became of an order is said only once the app has gone, and a refusal stands until the next order. A unit test, red with each of four faults; the check over the compositor runs now.
  - What other people's apps hold, for a screen reader, is a task of its own: T2526.
- 2026-12-29T04:18Z Both open jobs passed, and b396b6e3bb is handed in for the 69th.
  - gh-52439855016 (arm64, b396b6e3bb): memory-question, memory-guarded three times, questions and dialogs with 0 failures. The line on a late refusal was red in both parts with each of its two faults.
  - gh-52434947637 (x86_64, 9fd7541cd4): 0 failures, its four faults seen, and Orca says each step.
  - gh-52447584958 runs the late refusal on x86_64.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T07:44Z assigned: kit-coordinator
