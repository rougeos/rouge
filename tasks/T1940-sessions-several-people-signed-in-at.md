---
id: T1940
title: Sessions: several people signed in at once, one in front
status: in-progress
owner: t1940-between
area: os
created: 2026-12-27
updated: 2026-12-29T04:17Z
blocked: At work: a change of person, first by the account service alone, then with both people's programs going on (pieces 4a and 4b, which land together after both outside readings). The trial with a desktop that hangs is done: the next person comes forward in 0.14 s.
parent: T1939
---

## Goal

A second person signs in to a desktop of their own while the first one's stays open and locked behind it (D252, the owner's answer to T1276). This is the base system's part. The page that comes first is Kit's T1939.

What is there already: several people's folders can be open at once (test HC7), and a restart names the others who are signed in (D422).

What is missing:

- Each session gets a virtual terminal of its own. Today it is fixed at 8 (spec 34).
- The sign-in screen may come over a locked session of somebody else. Today it comes only over nothing, a session that is no person's, or the same person's own.
- A sign-in while another session runs, and the way back to a session that is open and locked, always with its person's password.
- What belongs to the session in front alone: the screen, the keyboard, the camera, the microphone, the sound. What the login service and the sound server do about it by themselves is read on an image first.
- When memory runs out, apps of the people behind are paused before those of the person in front (T1308).
- The sleep times, updates and the space on the disk with several people signed in.

## Done when

- [ ] The page (T1939) is agreed, with what belongs to the base system in spec 34 and spec 26
- [x] Two people signed in on an image: each comes to the front with their own password only, and neither sees the other's screen
- [ ] The camera, the microphone and the sound follow the session in front, seen in a test
- [x] The time from one person's locked screen to the other's desktop has a limit in the tests

## Log

- 2026-12-27T03:37Z The desktop's coordinator has our part and what we would like the page to settle first:
  - what a session behind may go on doing
  - one way only between two people, always with a password
  - what the desktop behind costs, and that a refusal comes before the password when memory is short
- 2026-12-27T03:58Z The page's draft (T1939) is read and agreed for the base system's part. What is settled for us:
  - A password goes only into the person's own locked screen, or into the sign-in screen when they have no session. So the sign-in screen comes for somebody who is not signed in, and when the session in front ends.
  - Camera, microphone and speakers go one way: a sandboxed app reaches them only through its person's own sound server, so that server lets go of them when its session leaves the front, and takes them again when the session is opened, not when its locked screen comes.
  - Read on the test PC: each output of a sound card can be opened by one program at a time. If the sound of a desktop behind is to go on, the whole computer needs one common sound server. The page says so in the owner's question.
  - Before anything is built: a trial on an image with two people signed in, for what an app keeps that has a device open, sticks, security keys, drawing with the card from behind, the memory of a second desktop, and what a program of one person can read about another's.
- 2026-12-27T04:16Z started
- 2026-12-27T04:16Z assigned: t1940-trial
- 2026-12-27T04:16Z Trial started: an image test (G27) with two people signed in, on branch base/two-people.
- 2026-12-27T04:22Z The test G27 is written and passes its local checks; it waits for main's image run to end before its first push.
- 2026-12-27T04:38Z Kit's readers of the page for several people (T1939) are back. Agreed between OS and Kit:
  - The account service alone changes who is in front, one change at a time. Only where it does not answer may the start screen of the computer come forward without it.
  - The right to change sessions closes with piece 3, and Kit's piece 5 lands before our piece 4.
  - Room for the sign-in screen, one password check and one change is kept free from the second sign-in on.
  - A desktop opens by a word of the service on the compositor's own connection. The file that says it today goes when both sides have the word.
- 2026-12-27T04:39Z G27 now also asks what the readers of the design raised (devices at a locked screen, sound release, a crash behind, paused apps, weights).
- 2026-12-27T05:23Z G27 pushed to base/two-people after main's image jobs passed; the run is under way.
- 2026-12-27T05:58Z First G27 run passed (run 52062318271): keys and pictures hold with two people. Second run pushed to fix four faults of the test's own measurements.
- 2026-12-27T06:32Z Two rounds of G27 green (runs 52062318271 and 52065862138, branch base/two-people at a86def2b0). Facts are with the OS coordinator. Not tried: camera, headphones (no such device in the VM).
- 2026-12-27T06:34Z The trial with two people is read by the coordinator, and its answers are with the desktop's side for the page (T1939). What it says for the base system:
  - Sound goes over to the person in front within 0.1 s, by itself.
  - When the one in front signs out and another stays, the screen stays black today. The first piece repairs that.
  - A smaller share of the processor for those behind works on a whole person, not on their apps alone. It is raised again before a change begins.
  - A second desktop takes 350 to 400 MB, about 540 with its first apps.
  - Not tried: a camera, Bluetooth headphones, real hardware.
  - The trial's test (G27) stays on its branch and grows into the tests of the pieces.
- 2026-12-27T08:14Z blocked: The trial is done and its results are in the page. The next step here, the change of who is in front by the account service alone, waits for T1980 (a terminal for each session, in review) and for the desktop's own word that a session is opened (Kit, T1939).
- 2026-12-28T01:57Z blocked: The trial is done and its results are in the page. Left here: the change of who is in front by the account service alone. It waits for the desktop's word that a session is opened (the fifth piece of T1939).
- 2026-12-28T06:13Z The owner answered T1939: the sound of a desktop behind stops, and an administrator may sign somebody out (T2307). The base's order does not change.
- 2026-12-28T06:57Z Kit's pieces are tasks now: T2313 (the desktop says that it is locked), T2314, T2315 (the compositor's half of the change, piece 5), T2316 and T2317. Piece 4 here waits for T2315.
- 2026-12-28T07:55Z Piece 4 started: reading Kit's lines between the compositor and the account service, design only.
- 2026-12-28T07:59Z Piece 4: the design is with the OS coordinator. No code.
- 2026-12-28T08:01Z The design of piece 4, changing between two people, is accepted and with Kit (its T2315). Before it, the password check's socket is opened to our own sessions alone; that is at work on a branch of its own.
- 2026-12-28T08:10Z The desktop's side says yes to the design of piece 4 and to its order, with seven remarks that are taken over. The words come first, against a stand-in on their side.
- 2026-12-28T08:12Z The password check's socket is opened to our own sessions alone: pushed on base/check-socket (bcb16e1c4), runs under way.
- 2026-12-28T08:15Z The password check's socket is opened to our own sessions alone: the change is read and accepted, its runs are under way (52254468369, 52254468290), and both outside readings have begun.
- 2026-12-28T10:26Z What lies below /var is mounted nosuid and nodev: pushed on base/var-nosuid, run under way.
- 2026-12-28T11:19Z blocked: At work: a change of person, first by the account service alone, then with both people's programs going on (pieces 4a and 4b, which land together after both outside readings). The trial with a desktop that hangs is done: the next person comes forward in 0.14 s.
- 2026-12-28T11:29Z What lies below /var is mounted nosuid and nodev: run green. The change between two signed-in people is next, on base/between-people.
- 2026-12-28T11:32Z The storage below /var is mounted so that no program in it can gain rights: green on an image. The change between two people's desktops (piece 4b) is being written now.
- 2026-12-28T12:04Z The account service's half of changing between two signed-in people is written and read by the coordinator. It is off until an image switches it on, and the desktop's half comes from Kit.
  - Six points go back: a change that was given up must also undo a switch that is still on its way, one time limit for everything before the switch, and smaller ones.
  - After them it goes to both outside readers.
- 2026-12-28T12:19Z All six points are repaired and read. The service now watches for a switch that comes late, and brings the one who asked back. Both outside readers have the whole piece: the words between the service and the two screens, the change itself, the check's socket, and how /var is mounted.
- 2026-12-28T12:30Z Both outside readings are judged. Nine points go back for repair, most of them about what happens when one side ends or answers at an awkward moment in the middle of a change. One suggestion is not taken. The changed parts are read once more, by one reader.
- 2026-12-28T12:57Z started
- 2026-12-28T13:07Z The accounts jobs of adb81e29f are green on an image (run 52293289266): ten jobs, every row read by name, none red.
  - The lock screen's password check: LK1 to LK6 and WT1 to WT3 pass.
  - Accounts, sign-in and sign-out: O1 to O36, HC1 to HC7, AC1 to AC13, FA1 to FA4, GB1 to GB9, and the stress parts pass.
  - No row makes a change between two people: that is off in the image. The run is of the commit before the nine repairs.
- 2026-12-28T13:09Z assigned: t1940-between
- 2026-12-28T13:18Z The account service's own tests take over 20 minutes instead of 4: the shared build machine is out of memory and swapping, and tests with time limits fail for that alone. The change's tests get limits that a busy machine keeps.
- 2026-12-28T13:31Z The account service's own tests are stopped on the shared build machine, at the coordinator's word: 340 had passed or failed after 23 minutes, four had not ended, so there is no result for the nine repairs yet.
  - The tests are not what is slow. The same suite took 59 s there this morning and 3.7 minutes later on. After it was stopped, the kernel went on using 6.7 of the machine's 9 processors for other programs.
  - Without a build: the missing tests and a simpler form of the change are written, and wait for their first run.
- 2026-12-28T13:35Z The nine repairs have their real commit message and are with the coordinator to read; not pushed, and not yet compiled or tested in this form.
  - Reading the whole once more found two small faults of the same kind, both repaired: a question to the login service that has no answer sent back a person who was already on the screen, and the one who asked could be told that they are back a moment too early.
  - Seven new tests are for repairs that had none. A simpler form of the change is proposed beside it.
  - Next, once the build machine is free: the full tests, then each repair taken out once.
- 2026-12-28T13:35Z Corrected: six new tests, and two that see more than before (not seven). The stopped run went on for 26 minutes, with 340 tests passed, 12 failed and 4 not ended.
- 2026-12-28T13:38Z The next version is written, not compiled yet: the build machine was too slow. A simpler form of it is chosen.
- 2026-12-28T13:48Z Three commits more on the branch, not pushed: the simpler form, the end of the other session seen at once after the switch, and G27's part that makes the change through the account service.
  - The source check passes on them: 34 passed, 3 need Linux.
  - Nothing of them is compiled yet: the full suite and 30 take-backs are in line on the build machine.
  - G27's part has a stand-in for both desktops. It does not show the locked screen, the time to a real first frame, or where the keys go, and says so.
- 2026-12-28T14:09Z The branch compiles. Its full test run is not green: it was stopped at its limit of 4 minutes, where it usually takes one.
  - 360 tests passed, 2 failed, 1 had not ended, 83 need root. All 45 tests of the change and of its connection passed.
  - The two that failed are in the disk encryption part, which this work does not change. Why they failed is not known yet.
  - No take-back has run: they wait for a green run.
- 2026-12-28T14:14Z The coordinator has read the branch, and it is pushed at d32769dc5. The image run with the new part of G27 is 52312099616.
  - The full test run and the 30 take-backs run on hosted runners, because the Mac was too busy to judge by.
  - A known limit stays: where the other person is signed out in the seconds after the switch, the sign-in screen can stay in front.
  - What would lift it: the screen rules ask the account service whether a change is under way before they bring the sign-in screen (piece 4d).
- 2026-12-28T14:34Z Each of the 30 repairs taken out once fails its own test, on hosted runners. The unchanged code passes in all five groups.
  - The full test run there: 362 passed, 1 failed, 83 need root. The three tests in doubt pass, so that was the load of the Mac.
  - The one that failed is in a part this work does not change, and passed in earlier runs. It is with the coordinator.
- 2026-12-28T14:58Z The image run 52312099616: the image is built, and G27 is red in its new part only. The cause is the test, not the service.
  - It brought the second sign-in screen while the service was still closing the first one, so the second person never signed in.
  - The part now waits for that, and stops with one line where a condition is not met. It runs alone against the same image: 52320587410.
- 2026-12-28T14:59Z A second known limit, now in spec 26: a sign-in screen that is brought forward in the first moments after a sign-in is closed with the old one.
  - What would lift it is the same as for the first: the screen rules ask the account service whether a change is under way (piece 4d).
- 2026-12-28T15:33Z The image run with the change through the service is green: 52320587410 at 0e40c78c2, G27 with every one of its lines read, and the sign-in of two people beside it.
  - With stand-ins for both desktops a change takes 0.12 s each way, so it shows neither the locked screen nor the time to a real desktop, and no "Done when" item is ticked for it.
- 2026-12-28T15:45Z Where the image has changes between people switched off, the service now says and takes nothing of them: the check's connection is to the byte what it was before. Pushed at e3f641401; the image run is 52329034427.
  - A lock that is owed is forgotten once the computer has slept, and what there has to be before an image switches changes on is written in spec 26 (18.4) and in the code.
  - The full test run before the last commit: 366 passed, 83 need root, and 1 failed, the test that was in doubt.
  - That test is repaired by the last commit. It found a library's own copy, which only unoptimised builds have; the build that ships is optimised.
  - Nine repairs taken out one at a time each fail a test of their own.
- 2026-12-28T16:01Z The account service's own tests with root's rights are green in the hosted run. Its test on the image is going.
- 2026-12-28T16:01Z The outside reading of e3f641401 is in. The order of the locks, the way of a password, who may speak and the switched-off state were found right; review points on the limits and on who comes back are being repaired, each with a test that fails without it.
  - What a session owed after a refused change is no longer kept: the desktop's side has confirmed that its own lock makes it unnecessary.
- 2026-12-28T16:12Z The review points of the last outside reading are repaired in one commit, which waits for the coordinator's reading and for the end of the image run 52329034427.
  - Waiting words lift no limit any more; one who has crashed during a change is brought back with their new session; and where they have none left, the sign-in screen comes.
  - Each of 13 repairs taken out alone fails a test of its own, and the unchanged code passes (54 tests). The image test has two new cases, which have not run yet.
  - A third known limit is in spec 26 (18.4). It takes two faults at once: the account service ends right after a switch, and the other's desktop hangs before its first picture.
- 2026-12-28T16:15Z The points of the last reading are repaired and read by the coordinator (commit 729929cb1, not pushed yet: the run before it is still going). The unit tests are green, and each of 13 faults put in on purpose is found by its own test.
  - Next: one run on the image with two new cases, then the landing after the twentieth joint branch, switched off.
- 2026-12-28T16:23Z The image run 52329034427 at e3f641401 is green, and so is the one of the tests as root beside it. All 229 account rows are read: 227 pass, and two are recorded only, as before (O27, F8). The sign-in of two people passes with every line of the change read.
  - The review points and one more line of evidence in the image test are pushed at acf1bbc71, after the coordinator's reading. Their image run is 52335998605; two cases of the change run in it for the first time.
- 2026-12-28T17:10Z The image run 52335998605 is green, all of it.
- 2026-12-28T17:11Z The image run 52335998605 at acf1bbc71 is green, and so is the one of the tests as root beside it. Every line of the change in G27 is read, and all 229 account rows: the same as in the run before.
  - How long a change between two people takes, from the press to the other's first picture: 0.12 s and 0.15 s, on x86_64 in a virtual machine and with stand-ins for both desktops. The test allows 4 s.
  - Not measured: aarch64, which this run has no image of, and a real desktop's first picture.
  - Where something goes wrong: the one who asked is back 0.24 s after the other's session was killed, and 0.34 s after it ended for good. Where the one who asked has no session left, the sign-in screen is there after 5.4 s.
  - No "Done when" item is ticked: the locked screens and the time to a real desktop need the desktop's half in an image, no camera has been tried, and the page's part of spec 26 is not on main yet.
- 2026-12-28T17:24Z The merge with the twentieth is prepared for the twenty-second, and not pushed. It had two conflicts, both in one list of test parts, where both sides stay.
  - The merged code passes its unit tests (400 passed, 91 need root). It has run on no image yet.
  - Spec 26 (18.4) now has the lines of a change between two people as agreed with the desktop, with its limits and its three known gaps, in a section of its own.
- 2026-12-28T17:25Z Prepared for the twenty-second joint branch: merged with the twentieth, and the whole line between the two sides is written out in spec 26, section 18.4. Read and approved.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:13Z The password check's socket, open to our own sessions alone, is on main with the eighteenth joint branch (c679471ad).
- 2026-12-28T19:14Z Taken up again: the eighteenth to twenty-first are on main (c679471ad). Merging main into base/between-people.
- 2026-12-28T19:18Z Main (c679471ad) is merged and pushed once: f5ccb1918, for the twenty-second. No conflict; both sides' phases of G27 are there.
  - Source checks of the merge: 37 passed, 0 failed, 4 not run on the Mac.
  - Unit tests: os/accounts and os/peer are to the byte those that passed on 6fcb71ad6 (400 ok, 0 failed, 91 need root), so they were not run again here; the run on GitHub runs them once more.
  - Image run 52366927466 and accounts-root 52366927321 are started. The wait ends at 21:23Z.
  - The time of a change on aarch64 is still not measured. No run on GitHub gives it: G27 runs there on x86_64 alone. It needs an aarch64 image with this code, and G27 in a virtual machine on a Mac (os/tools/mac-vm test G27).
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:24Z accounts-root 52366927321 on f5ccb1918 is green. The twenty-second (9594c1e6f2) has this branch and T2442's; its whole run is 52378108775. G27 is read there too, and the time of a change on aarch64 is taken with that run's aarch64 image.
- 2026-12-28T20:51Z Image run 52366927466 (f5ccb1918, main c679471ad merged in) is green, and its rows are read: 236 account rows, 233 passed, O27 and F8 recorded as always, one not judged.
  - Against the last run: AC14, AC15, F17, F18, F29, F30 and F31 are new, from main, and passed. No row failed or is missing.
  - Not judged, in a green run: S-C-died, the account service ended during a shrink (T178). It was not tried: "only 1279 MiB free in the folder", and it needs 1500. In four earlier runs of the day it was tried and passed. Nothing of this branch is in it.
  - G27 passed in 192 s. A change between two people, with stand-ins for the desktops: 0.15 s and 0.11 s. Two real desktops, the one in front stopped: the other is on the screen after 0.14 s. Back after a failed change: 0.25 s and 0.33 s. The sign-in screen where nobody is left: 5.4 s. All as before.
  - F14: 83 checks, none failed; with another source silent an install took 1.0 s and 0.9 s, where 15 s is the limit. F30: 13 checks, none failed.
  - Every request was within its limit. Slower than in the last run: space 1.00 s (limit 2, 0.07 s before), update 0.63 s (limit 3, 0.15 s before), two sign-ins at once 4.52 s (limit 8, 3.48 s before).
  - No "Done when" item is ticked by this run: the change is still made with stand-ins, so neither the locked screen nor the time to a real desktop is shown, and no camera, microphone or sound was tried.
- 2026-12-28T20:56Z From T2143: G35, the network of a person's apps and containers, is green on an image (run 52377679034, branch base/home-relay). It is not on main yet.
- 2026-12-28T21:25Z The figure for aarch64, from the image of the twenty-second branch (run 52378108775), G27 in a virtual machine on the Mac: 0.09 s and 0.10 s from the press to the other's first picture, with stand-ins for the desktops.
  - Two lines of that run are red.
  - One is the machine's own: its disk carries a developer's key, and the line wants none.
  - The other: a change was answered with busy, as the one before it was probably still being given up. So the case after it, the other's session killed once in front, was not tried. Not settled yet; on x86_64 the same line is green in run 52366927466 (0.25 s).
- 2026-12-28T21:45Z The red line of the aarch64 run is settled: the test asked too early.
  - Where somebody's session crashes in the middle of a change, their new one can be in front before that change is over, and the service answers busy meanwhile. The test now waits for the service's word that it is over, 0.1 s in this run, and asks then.
  - Run again on the same image: the one who asked is in front again 0.24 s after the other's session was killed. The change itself took 0.11 s both ways.
  - Left red there is only the line about the developer's key, which the disk of that machine always has.
  - The repair is one commit on base/between-people, for the next joint branch.
- 2026-12-28T21:56Z The repair of the test is pushed on base/between-people at 5df4e7d1d3, read and approved, for the next joint branch. It starts no run.
  - The two-people test on x86_64 is read in the run of the final tree of the twenty-second branch; run 52378108775 is cancelled.
- 2026-12-28T21:56Z The run of the final tree is 52393649404.
- 2026-12-28T22:18Z The reading of run 52393649404 is prepared. It ticks no "Done when" item here by itself: the change is still played by stand-ins.
  - A test with two real desktops looks possible with the desktop that is on main, before the sign-in screen is one of the two sides. That is read in the source and not tried.
  - The first item waits for a few lines in spec 34: what goes with the session in front, and that each session has a terminal of its own.
- 2026-12-28T22:23Z The lines in spec 34 are written and approved: what goes with the session in front, and a terminal for each session. They are for the twenty-third joint branch.
  - Begun: a test with two real desktops, G45. Each comes to the front with its own password only, nothing of the other's desktop is seen, and the change has a limit from the press to the other's first picture.
- 2026-12-28T22:57Z G27 is green on x86_64 in the twenty-second's run (52393649404, 40764c5b9d): 74 rows, 174 s.
  - A change between two people, with stand-ins for the desktops: 0.11 s each way, from the asking to the other's first picture. Two real desktops, the one in front stopped: 0.16 s.
  - Back after a failed change: 0.25 and 0.35 s. The sign-in screen where nobody is left: 5.3 s.
  - No "Done when" item is ticked by it. The same change with two real desktops (G45) is written and on trial.
- 2026-12-28T23:47Z The test with two real desktops, G45, is green on the aarch64 image of the twenty-second branch: 40 rows, 111 s, a virtual machine with 2 GB. It is on base/two-desktops, for the coordinator to read, and not pushed yet.
  - From the press on one person's locked screen to the first picture of the other's: 0.17 and 0.20 s. The limit in the test is 4 s.
  - The password of the one who asked is refused on the other's locked screen, and the other's own opens it, both ways.
  - The screen was read 366 times between the lock and the right password: no window of either was on it.
  - Seen red on purpose, with one password for both: the four rows on the password and on what is seen, and no other.
  - Played by the test: the sign-in screen, and the name in the button's word, until the sign-in screen can be one of the two sides.
  - Not shown yet: x86_64. The items on it are ticked after a hosted run.
- 2026-12-28T23:50Z The two commits are read and pushed: the lines in spec 34 (base/between-people) and G45 (base/two-desktops). G45 gets a hosted run on the twenty-third's image next.
  - Begun: the sign-in screen as one of the two sides. What it says and hears is written down first, for the coordinator; no code yet.
- 2026-12-28T23:57Z The sign-in screen's side of a change between two people is begun: base/sign-in-screen-side, on top of base/two-desktops.
  - Written, not yet compiled: the words on the sign-in screen's socket, the sign-in screen as either side of a change, a sign-in as a change, the refusal where there is no room for another desktop.
- 2026-12-29T00:54Z The sign-in screen's side stands, local, not pushed: 463 unit tests pass, and each new one was seen red with its piece taken out.
  - G45 is rewritten for the real sign-in screen, with no stand-in. It has not run yet: it needs a machine of 4096 MB, and the Mac has no room for one at the moment.
  - Next: the coordinator reads the range.
- 2026-12-29T01:19Z The range is ready to be read: 6b31f975f8..d2422934ab, local. G45 as rewritten has still not run: no room on the Mac between 00:25 and 01:20Z.
- 2026-12-29T01:22Z The sign-in screen can now be one side of a change between two people. The code is written and read, and is with the outside readers.
  - A second person can sign in beside the first only while about 1.5 GB of memory is free, so on a computer with 2 GB never. That is a first limit, from a virtual machine.
  - The test with two real desktops was rewritten for it: only the hands are the test's now. It has not run yet.
- 2026-12-29T01:31Z checked: Two people signed in on an image: each comes to the front with their own password only, and neither sees the other's screen
- 2026-12-29T01:31Z checked: The time from one person's locked screen to the other's desktop has a limit in the tests
- 2026-12-29T01:31Z Two people with real desktops, tried on the twenty-third's image, and green (run 52424107719).
  - From the press on one person's locked screen to the other's locked screen: 0.42 s one way, 0.40 s the other. The test's limit is 4 s.
  - Each desktop opens with its own password only. The password of the one who asked is refused there.
  - About 190 pictures of the screen were read each way, none with a window of either person before the right password.
  - With the second desktop 2.1 of 3.9 GB of memory were still free, 770 MB less than with one.
  - Left: the sign-in screen in between was played by the test. With the real one it runs next, on the branch of that part.
- 2026-12-29T01:33Z Both outside readers have answered on the sign-in screen's half. Neither found a way in without the password, or two steps that wait for each other.
  - To repair: a desktop could still be told to open when the person at the sign-in screen had left in that moment. It is that person's own desktop and their password was right, but it is not what we promise.
  - To try: at the end of a change the one set of rules for the screen decides whether the sign-in screen is stopped, and no longer the account service too.
  - Smaller points and four tests that judged too little are repaired with it.
- 2026-12-29T01:58Z The points of both outside readers are repaired; the repeated tests still run, then it is committed.
  - At the end of a change the rules for the screen decide alone whether the sign-in screen is stopped, and nothing else changes the screen until they have. That took a line out instead of adding one, and it also covers a third person who has come forward meanwhile.
  - A desktop is told to open only while somebody waits at the sign-in screen, looked at right before.
  - The memory limit counts desktops and no longer everybody who is signed in: a small computer keeps nobody out because somebody is signed in from afar.
  - Checked: 467 tests of the account service passed, and the source checks. Two of the new tests could fail by chance on a busy machine; that is repaired, and they are run thirty times.
  - Left: the test with the real sign-in screen in between has not run yet. It runs on a hosted machine after the push.
- 2026-12-29T02:20Z The repair is committed (daf181fdec, signed, not pushed) and goes to the coordinator to read.
  - Thirty runs of the changed parts' tests, three at once, had no failure. Each piece of the change was taken out once, and a test failed each time.
  - Next: one hosted run with the image and the two tests of this part (G45, G27).
- 2026-12-29T02:22Z The repair of the sign-in screen's side is read and pushed with main merged into it. Its first run on an image has begun (52432487496), with the way from one person to the other by the real sign-in screen, and the service's tests as root beside it (52432485282). An outside reader has the functions that changed.
- 2026-12-29T03:02Z Run 52432487496 on `base/sign-in-screen-side`: the image is green, and two tests are red at one row each (G27, G45).
  - Both rows ask whether the account service has told a session, or the sign-in screen, about the other person. The cause is being looked for; the rows behind them have not run yet.
- 2026-12-29T03:07Z Image run 52432487496: both red rows (G27, G45) are the test's own way of asking, not the service.
  - G27: a session is told to open at its sign-in, so its first word is no longer its last; the test wanted the last.
  - G45: the sign-in screen's own lines were read by its unit, where only the system's are; now by the name it writes under.
  - Both repaired; the review points are written, each test seen red without its repair. Now both tests on a machine here.
- 2026-12-29T04:17Z The two red rows of run 52432487496, settled: both are the tests' own way of asking. The service and the desktop said the right thing.
  - G27: a session is now told to open as it comes forward at a sign-in, so its first word is no longer its last. The test looked at the last only.
  - G45, two faults: the lines were asked for by the unit, which has only the system's own; and the desktop writes "get ready", where the test looked for "get_ready". The entry of 03:07Z named only the first.
  - Tried on a machine here with the repaired G27 and this service: 75 of 77 rows green. One red row is always so on a developer's machine. The other pressed again while the change before was not yet over and was told busy, as it should be; the test waits for that now.
  - Next: G27 and G45 once more with the repaired tests.
