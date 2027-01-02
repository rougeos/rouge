---
id: T426
title: Restore the user’s apps and windows on restart
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2027-01-02T10:20Z
blocked: Steps 3 and 4 are on main. Step 6 waits for T1139's answer and the drawing's round; the return after a restart is still to be shown on the image.
---

## Goal

The owner, 2026-12-21

“The compositor should also be able to restore apps and their windows on restart, like macOS does. Let’s add it as a goal and notify the kit coordinator.”

The compositor and desktop session should bring back the apps that were open and match their windows to the saved arrangement. This includes the restart after an OS update. Coordinate with OS on activation after sign-in and Apps on restoring the contents. See T412, T423, T112 and T122.

## Choice

Your goal: after a restart, your apps and their windows come back, as on the Mac. The design is ready and nothing is built yet.

How it would work: you sign in and the desktop is there at once. The app you had in front opens first, then the others, two at a time, each window in its old place. An app that quit by a fault is not opened again by itself. If bringing the apps back makes the desktop crash, it does not try again by itself: the menu bar offers it.

Four choices, each with what I recommend.

When does this happen? After every end: a restart, an update, a sign-out, a crash and a power cut. The other way: not after a sign-out, which would then mean that you are done.

How do you choose? A setting that is on, and a box named Open these apps again wherever the desktop asks before a restart or a sign-out. Shift held as the desktop appears leaves everything closed that once.

And apps we did not make? They are opened again too, though most will not show what they had open. A missing app is worse than one that starts afresh.

What do you see while an app comes back? Nothing in its place until its window is ready; its icon says that it is opening. The other way: a picture of the window as it was, as the Mac does. That keeps pictures of your windows on the disk, in your locked folder. It fits better later, with updates of an open app, which need the same pictures.

1. Yes to all four
2. Yes, but not after a sign-out
3. Yes, with the picture of the window from the start
4. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-24T00:21Z option 3: Yes, with the picture of the window from the start; Picture of the window, grayed out + a spinner. Like on mac.

## Done when

- [x] Propose the restart lifecycle, including which apps reopen, sign-in, missing apps or displays and failure recovery.
- [ ] Demonstrate relaunch after restart with two apps, several windows and an unfinished draft, including reachable fallback when a display is missing.

## Log

- 2026-12-22T04:19Z Placed in the plan by the coordinator, queued, to be designed as one piece with T423 and the seamless-update mechanics (T112, Q165), and shown to the owner before anything is built.
  - From the OS coordinator, facts the design is written against: after a restart nobody is signed in and a person's folder is locked, so nothing of theirs is started before sign-in; relaunching happens in the person's session, started by the session as any app start is. That path exists today, and it is the same after an OS update's restart or a going back.
  - Open on the base's side, to name and not assume: how many apps may be started at once at sign-in before the memory rules apply (D173, D197), and whether an app relaunched this way counts as started by the person for what its sandbox may do.
  - Open on the desktop's side: which restarts count, the person's control (restore or start clean), an app that does not restore itself, other toolkits' apps, a screen that is gone.
- 2026-12-23T23:18Z started
- 2026-12-23T23:18Z The design is begun (t486-app-lifetime, given by the kit coordinator). First what exists: how an app keeps its state (D501, T412), T423, T112 and Q165, and the session protocol for windows.
- 2026-12-23T23:22Z The design is written, with T423's half in it, and waits for the kit coordinator's reading: kit/docs/proposals/restoring-apps.md on kit/t426-restore-apps, 0bc022d93. Nothing is built.
  - The desktop remembers which apps were open and where each window was; the app remembers its windows and their content; they share the window's id.
  - The record is kept as things change, so a power cut leaves the same one as a sign-out. A restore that brings the desktop down is offered the next time, not repeated.
  - The id travels by the public protocol for restoring windows, so other makers' apps can use it too.
  - Four questions for the owner are at its end, each with a recommendation.
- 2026-12-23T23:30Z The coordinator accepted the design (T423's half with it) with four points, now settled on the page:
  - An end on purpose (a sign-out, a restart, an update, or the compositor asked to stop) takes the mark out, so only a crash or a power cut leaves it.
  - Coming back is no way to run unseen: an app that shows no window for `restore` ends, unless it may stay as any app may, and it leaves the list.
  - Shift is read once, as the desktop shows its first picture, and only at a sign-in.
  - The public protocol is at version 1, in its testing stage. A breaking change comes under a new name; the compositor then offers both.
- 2026-12-23T23:31Z checked: Propose the restart lifecycle, including which apps reopen, sign-in, missing apps or displays and failure recovery.
- 2026-12-23T23:31Z asked: Your goal: after a restart, your apps and their windows come back, as on the Mac. The design is ready and nothing is built yet. How it would work: you sign in and the desktop is there at once. The app you had in front opens first, then the others, two at a time, each window in its old place. An app that quit by a fault is not opened again by itself. If bringing the apps back makes the desktop crash, it does not try again by itself: the menu bar offers it. Four choices, each with what I recommend. When does this happen? After every end: a restart, an update, a sign-out, a crash and a power cut. The other way: not after a sign-out, which would then mean that you are done. How do you choose? A setting that is on, and a box named Open these apps again wherever the desktop asks before a restart or a sign-out. Shift held as the desktop appears leaves everything closed that once. And apps we did not make? They are opened again too, though most will not show what they had open. A missing app is worse than one that starts afresh. What do you see while an app comes back? Nothing in its place until its window is ready; its icon says that it is opening. The other way: a picture of the window as it was, as the Mac does. That keeps pictures of your windows on the disk, in your locked folder. It fits better later, with updates of an open app, which need the same pictures. (1: Yes to all four; 2: Yes, but not after a sign-out; 3: Yes, with the picture of the window from the start; 4: Not yet: I will say more in the thread)
- 2026-12-23T23:50Z The restore launch carries the ids of the windows that were open, in one delivery, and never reaches a running app. An empty list opens none of the old ones.
  - A window without an id is not in the list. The app has one place for all of those, which its next window without an id takes; a chooser, Quick Look or a transfer brings no folder window back.
  - On kit/t426-restore-apps, no run.
- 2026-12-23T23:52Z An app that the person opens before its turn comes back at once with its restore launch, and their own launch follows as a second one (the coordinator's word, #8681). Page at 06f829195, for the seventh tree.
- 2026-12-24T00:21Z answered: option 3 (Yes, with the picture of the window from the start); Picture of the window, grayed out + a spinner. Like on mac.
- 2026-12-24T00:23Z -
- 2026-12-24T00:31Z The page has the owner's answers and a section on the windows' pictures (kit/t426-restore-apps, 0ad0ac17f; design only, for the coordinator's reading):
  - Taken at every end on purpose, and otherwise about 5 minutes old at most. One file a window, in the person's locked folder, deleted when the window is back.
  - Shown gray with a spinner in the old place; Close takes the app off the list. After 10 s it turns into the frame alone with "taking long to open".
  - Measured on 14 designs at a sharp display's size: at half size 0.1 to 0.3 MB on the disk and 2 to 4 ms to pack; whole, 0.3 to 0.6 MB and 7 to 11 ms. The copy out of the graphics card is not measured.
- 2026-12-24T02:11Z Nothing to do on my side now. The page is at 372d0fc63 on kit/t426-restore-apps, for the seventh tree. It waits for the coordinator's decision record, for both outside readers, and for the owner on private windows of other makers' apps; step 1 is not begun before that.
- 2026-12-24T02:26Z The page is on main in 2406bd2dc.
- 2026-12-24T04:06Z blocked: waits for the answer on T1139 (which windows get a picture) and for the outside readings of the page; its steps are built on T662 and T820
- 2026-12-24T04:06Z Nothing is being worked on here now. The page is on main and D242 is recorded.
  - Step 1 starts when T1139 is answered, the page has been read by both outside readers, and T662 has landed.
- 2026-12-24T04:08Z Both outside readings of the design are under way, on the version with the windows' pictures (in the seventh tree).
- 2026-12-24T04:18Z Both outside readings of the design are done and judged by the coordinator: 29 and 24 findings, most of them taken.
  - The page is written once more, with these changes in the main: one record a window with a state, kept by the compositor; the guard against a broken restore begins before anything is read; pictures never hold up the first frame and are bounded for each app; the app learns from the compositor which of its windows wait; closing a picture closes one window; every picture has an end.
  - No second outside reading of the page; the code goes to both readers.
- 2026-12-24T04:21Z unblocked
- 2026-12-24T04:21Z Both outside readings of the page are back, and the coordinator has ruled on them in 16 points (#9355). I rewrite the page once, no code.
  - The base system is asked for a word at every end of the session, before the first app is told to end (point 12).
- 2026-12-24T04:28Z The page is rewritten along the coordinator's 16 points: kit/t426-restore-apps, 63ba445ed. Text only, for their reading.
  - One record in the compositor, with a state for each window, so a second restart in the middle of the first loses nobody.
  - The app asks the compositor which of its windows wait, so it makes no difference who starts it.
  - The end of the session is told in three ways, settled with the base system (#9365): the login service, a call before a sign-out, and the compositor's own order to stop.
  - Found on the way:
  - An app's first window is committed before its code has run, so its name would come too late. The renderer needs one change there.
  - An app needs a way to say that a window does not come back: isRestorable.
  - Not tried yet, and marked so on the page: asking the kernel for a held Shift, and the compositor's line at the login service.
- 2026-12-24T04:28Z blocked: waits for the kit coordinator's reading of the rewritten page, and for the answer on T1139 (which windows get a picture); its steps are built on T662 and T820
- 2026-12-24T04:29Z The page is accepted at 63ba445ed (kit/t426-restore-apps), with what both outside readings brought.
  - Three points for the build: nothing of the old session is drawn before the setting is known; the wait of the first window for its name is measured alone, first; the two things not tried yet are tried at the start of their step.
  - Next: the page lands with the next tree, then step 1 (the public protocol, the places, the record).
- 2026-12-24T04:30Z The page is accepted by the coordinator at 63ba445ed (#9373), with all nine departures. It goes into the tree after the one that is landing now.
  - Three things hold for the build:
  - If the record is not read within the 100 ms, nothing of the old session is drawn, not even frames: the setting and Shift are not known yet. One check with a record that reads slowly.
  - The first window's commit that waits for the id is measured alone, before step 2: the first frame of Files and Tasks, by turns, 40 starts a side. If it costs more than a frame, the coordinator hears it first.
  - Shift from the kernel, and the line at the login service from the user manager, are tried at the start of step 3.
  - Order: T662 step 3 once the seventh tree is on main, then step 1 of this page.
- 2026-12-24T04:30Z blocked: step 1 begins after T662 step 3, which waits for the seventh tree on main; the pictures also wait for the answer on T1139
- 2026-12-24T05:05Z The page's earlier form is on main; the accepted one, 63ba445ed, comes with the next tree.
- 2026-12-24T05:07Z The base system's half of the word before a sign-out is built (T1223, not on main yet): Ending() is called once before the first signal, has one second in all, and is never taken back. At a restart it may come after the login service's own word: the second one does nothing.
- 2026-12-24T05:12Z started
- 2026-12-24T05:12Z Step 1 begins (the compositor: the session protocol, the places, the record and its limits, T423) on kit/t426-places, from main.
  - Written so far: the store of places with its shares and its unit tests, no protocol and no file in it. Next: the file and its thread, then the protocol.
- 2026-12-24T05:19Z Step 1 is written whole and compiles for the first time in gh-51516628231 (kit/t426-places 98e638d1a), with its unit tests and its step of the headless check, windows_return.
  - What is in it: the public session protocol; the places by app, session and name, with their shares; the file, written by a thread of its own, aside, synced and renamed; the display's maker, model and serial from what it says of itself.
  - A window that comes back is offered its size, and keeps the place it had even if the screen was smaller in between.
- 2026-12-24T05:29Z Step 1, second job: it builds, 317 unit tests pass, the first six checks of windows_return pass. The probe then gave a window back before its decoration, which is an error of the protocol; repaired (19260efeb), third job started.
- 2026-12-24T05:34Z Step 1 passes on both painters (hosted job gh-51518047604): 317 unit tests, windows_return with 99 checks in about 5 s a painter.
  - Reading its output showed four checks that could not have failed (a bar that comes late, moved since, full screen from maximized, a removed session). They are repaired, and a job now takes each part of the step out once, 16 faults.
- 2026-12-24T06:00Z Step 1, the first whole workflow (51520036408 on 7cca26d96): Clippy and every other step pass; two faults of the check, both repaired in 5b47bd623.
  - The check's bar had asked for no room, so that nothing moved.
  - The check's own table of who is offered what did not have the new protocol.
  - The 16 faults: 14 made their own checks fail. The two others (a new name of a place, placing again as the room changes) run again with the repaired check (gh-51522495169).
- 2026-12-24T06:17Z Step 1's check is whole: 101 lines on both painters, and the last two faults are seen (gh-51523580015). It found one real fault: a window that came before the shell's first bar stayed where it was once the bar took its room; repaired in ba4255bc5. The compositor's workflow runs on that head (51524457589).
  - Measured before step 2: what it costs that a window's first commit waits for the app's first content, which knows the window's id (gh-51523610099; one module, by turns, 40 starts a side, our compositor headless, the CPU painter).
  - Files: +0.5 ms at scale 1, 0.0 ms at 2. Tasks: +0.8 ms at 1, +0.6 ms at 2 (from the first content to the first frame, by pairs).
  - From the app's start: 0.0 to +1.0 ms, inside the noise.
  - So far less than a frame. Not measured: a real graphics card, and that the switch held the commit was not looked at on its own.
- 2026-12-24T06:28Z Step 1 is ready to be read: kit/t426-places ba4255bc5, the compositor's workflow green on both processors (51524457589), the new step on both painters.
  - It goes to the coordinator and, through them, to both outside readers, since any app can reach it. The base system's coordinator has the head, for the state folder in the unit.
  - Next: step 2, the window's name in the framework, on a branch of its own on top of this one.
- 2026-12-24T06:47Z Step 1 has been read by the coordinator and by both outside readers. The protocol, the file and the shape stand; eleven repairs are asked for (what is kept when there is no more room, handles that outlive their session, a window that commits before its first picture, a write that failed), and they are made on step 1's own branch first.
  - Step 2 is begun and waits meanwhile: the renderer's change that leaves a window's first commit to us, the framework's side, and the new isRestorable.
- 2026-12-24T06:50Z Step 1's code read by both outside readers and by the coordinator. The protocol, the record and the shape stand. Eleven repairs go back to its agent, among them:
  - a window with a very long name stays tied to a session that has ended;
  - an app that commits once before its first picture loses the place it was promised;
  - the place of an open window can be dropped while those of closed ones are kept;
  - a terminal, which always draws another size than it was offered, can stay under a bar that comes later.
  - Each gets a check that fails today. Step 1 goes into the tree after the next one.
- 2026-12-24T07:13Z Step 1's eleven repairs: written and compiled; ten other steps of the compositor's check pass with them. Of windows_return the case of a window that is hidden and shown again failed, by the probe, which did not say the title again; repaired (a2a369556) and running again.
  - Step 2, meanwhile: its tests, its behaviour part (window-names), what an app writes, and the renderer's change as a proposed patch are written on kit/t426-names, with step 1's repairs merged in (fe58105ea). Its first build is under way; nothing of it has run yet.
- 2026-12-24T07:27Z Step 2 compiled and ran for the first time, against the renderer with the proposed patch (gh-51533703256): the part window-names 18 PASS, the package's node tests 6 PASS. The job as a whole failed: the interface list has 294 fields where the code has 295, and the unit tests stopped there, so the core's tree tests have not run yet.
  - Two of the 18 could have passed without the window having been moved at all; they judge the move now (7e1dad968), and the run is under way again.
  - Not shown yet: that each of these checks fails without what it is for.
  - Step 1's repairs (a2a369556): 324 unit tests and 141 checks of windows_return pass. Faults 14 to 26 are each caught; 1 to 13 are running, and so is the new check on the sources from before the repairs.
- 2026-12-24T07:32Z Step 1's repairs: of the 26 faults put in, 24 are caught by a named check and 2 were caught by nothing (gh-51534306605, gh-51534322738).
  - A window with a name over 128 bytes that the session does not hold (repair 1): the check did not try a second window by that name.
  - An open window's place that goes for want of room (repair 3), where the session says which are open: with one window open its place is back at the next write, and nothing showed. The places' own unit test did catch it.
  - Both have a case with a real client now (14bdbabf0), which is running with those two faults. The repairs themselves are unchanged.
  - The new check on the sources from before the repairs stopped early: it fails there for repair 2, and had reached no other. A run that goes on past each such place is under way.
- 2026-12-24T07:43Z Step 1's repairs: all 26 faults are caught by a named check now, after two cases more (gh-51534306605, gh-51534322738, gh-51536777979).
  - The new check on the sources from before the repairs (gh-51537472633): all 65 of its judging places were reached there, and 24 fail; two of those only because the probe had gone. Repairs 1 to 10 each have at least one that fails there.
  - Repair 11, the file, had only plain tests, which do not compile against the old sources. Two cases with the real compositor are written for it (565edd7a4), not run yet.
  - The desktop workflow runs on a7b25bf87.
  - Step 2: the second run is green (gh-51536048634): window-names 18 PASS, 638 unit tests, 6 node tests, against the renderer with the proposed patch. Its faults are running.
- 2026-12-24T07:44Z The accepted page is on main in 734413ee0.
- 2026-12-24T07:54Z Step 1: the desktop workflow is green on a7b25bf87, on both processors (51537714618).
  - main is merged in, over the eighth tree's head, as the coordinator said. The conflicts were three, and none changed what either side does.
  - New: in a session that names no state folder the compositor makes its own in the person's, with the rights 0700; one with other rights, of another owner or as a link is not used. Nested and headless keep nothing without STATE_DIRECTORY. Two checks that act as a session (session_ready, the framework's session_start) have a state folder of their own for it.
  - Two cases for the file (repair 11) and two for that folder are in windows_return.
  - The merged head 1ef1dfbca is being compiled for the first time, with the whole step, eight faults and the old code (gh-51540250786). The desktop workflow runs once after that.
- 2026-12-24T08:08Z Step 1 read whole by the coordinator at 1ef1dfbca (sessions, places, record, and what changed in scale, mode and state) and accepted: each of the eleven repairs is there and has a check that fails on the old code. The folder is made for the person alone, and nothing is kept outside a session.
  - It goes into the ninth build when its desktop run on that head has ended green on both processors.
  - For later: the sign-in screen will run the same program in a session of its own, and has no windows to keep. It must then keep nothing (T1276's step 8).
- 2026-12-24T08:14Z Step 2 (kit/t426-names): faults tried on 11989c290, hosted job gh-51538452757.
  - Caught by a named check: the word before an id left out, every window by one name, isRestorable left out, the id file readable by everybody, the app's first size over the one it had, --size left to the desktop.
  - The session's id not kept: only ended the check with an error of its own. The check now judges it.
  - A name that stays its window's until the toplevel goes: caught by nothing. There is a new check on the order of the requests (names.at-once.let-go), not run yet.
  - Two faults had no check named for them. One now expects the app to stop (the first commit does not wait), the other a unit test (a broken id file taken as it is). Neither has been tried yet.
  - Step 1's merged head 1ef1dfbca is merged into the branch in my worktree. Not compiled yet: its run starts once step 1 is named.
- 2026-12-24T08:21Z Desktop run 51542053018 on 1ef1dfbca read by the coordinator: green on both processors, 5,429 checks on each in the compositor's four parts, 152 more than main's, none failed and none unjudged. windows_return ran with both painters on both.
  - Step 1 is in the ninth build (kit/joint-i0, 424c7cddf) and lands with it.
- 2026-12-24T08:22Z Step 1 is ready to land: kit/t426-places 1ef1dfbca, with main merged.
  - Workflow desktop 51542053018 passed: the compositor's four parts on arm64 and x86_64, portal and touchpad on arm64.
  - Hosted job gh-51540250786 on the same head: 339 unit tests, windows_return 153 checks on each of two painters.
  - The report with the table of repairs 1 to 11 is with the kit coordinator.
  - Not run yet: session_start.py with a state folder of its own. It goes into step 2's hosted job.
- 2026-12-24T08:22Z Step 2: kit/t426-names pushed at 3b3d10a9d, with step 1's 1ef1dfbca merged. Hosted job gh-51544722949 runs on it: the compositor and windows_return, the module against the renderer's fork at pin-2026-12-24j with the proposed patch, the parts window-names and session-start, the node tests, and the unit tests of core and backend. The faults follow if it passes.
- 2026-12-24T08:41Z Step 2: hosted job gh-51544722949 on 3b3d10a9d failed on one check, names.at-once. All else passed: windows_return 79, session-start on both painters (so session_start.py with its own state folder has now run), 6 node tests, 649 unit tests.
  - The failure is a fault in the framework, not in the check. An app that closes a window and opens it again before the old one has gone got no name for the new one, because the old one still had it. The new window was then placed as a new one.
  - Repaired in f6b55f435: a window that was left gives its name to the next that asks for it. If something else is shown in it, it gives the name up.
  - Two new checks (names.while-it-goes, names.another-in-it), with a fault for each. Not run yet.
- 2026-12-24T08:49Z Step 1 is on main in 5d97a4e88: the compositor keeps where each window was, and gives it back to an app that asks by a name; kit run 51544126181 (arm64 and macOS) and desktop run 51544130785 (both processors), read job by job.
  - Next: step 2, the names in the framework, which needs a change in the renderer first.
- 2026-12-24T08:57Z Step 2: hosted job gh-51547895271 on f6b55f435. names.at-once passes, names.another-in-it passes, names.while-it-goes fails; all else as before.
  - Cause: a window that stays on the screen for another still draws what it had, so it counted as in use again and kept its name. Repaired in 83be48a71: only an open window is said to be there. The whole job and the two new faults run again on that head.
- 2026-12-24T09:04Z Step 2: faults on f6b55f435, hosted job gh-51547921579. Now caught by a named check: a first commit that does not wait, the session's id not kept, a name that stays its window's until the toplevel goes, a broken id file taken as it is, and the old name kept for what is shown next in a window.
  - A window that was left and keeps its name is tried again on 83be48a71, as its check failed on f6b55f435 without any fault.
- 2026-12-24T09:11Z A correction to the log of step 1: windows_return is 76 checks on each of the two painters, 152 in all, not 153 on each. None failed (gh-51540250786).
- 2026-12-24T09:12Z Step 2: hosted job gh-51550431634 on 83be48a71 passed: windows_return 78 (pixman), window-names 21 checks, 6 node tests, 649 unit tests. The two new faults are caught there too (gh-51550452103).
  - Main is merged with step 1 as it landed: 5d01dc6e1. Hosted job gh-51552896936 runs on it with every behaviour part about windows, against the renderer with the proposed patch, before the report.
- 2026-12-24T09:43Z For step 3, from the OS coordinator (on main at 803a3742d and 4f060e410): at a sign-out the account service calls Ending() on the compositor's session socket before it ends the first program. The compositor has 0.8 s to answer with an empty reply, once the record is written; after that the sign-out goes on. At a restart the login service gives that word, not the account service.
- 2026-12-24T09:45Z Step 2: hosted job gh-51552896936 on 5d01dc6e1, 21 behaviour parts about windows: 687 checks passed, 30 failed, 1 not judged. The failures are in launches, lifetime and quit-start; launches was also stopped by its timeout.
  - The job had built the module without the checks' hooks and had not built kit-system, which is my mistake. Several of the failures name the missing hooks themselves; for the rest it is not shown yet.
  - The three parts run again with both, on the same head: gh-51558487415. The renderer's pin waits for that result.
- 2026-12-24T10:00Z Step 2: hosted job gh-51558487415 passed on 5d01dc6e1: launches, lifetime and quit-start with the checks' hooks and kit-system, 298 checks passed, none failed, 4 not judged (the runner refuses the namespace they need).
  - All 27 checks that were red in gh-51552896936 pass now, so those failures came from how that job was built.
  - Reported to the kit coordinator, who has the code in the next tree and moves the renderer's pin.
  - Not covered yet: x86_64, and the rest of the kit workflow with the patched renderer.
- 2026-12-24T10:06Z Step 3, first the two trials that were asked for: the delay line at the login service from outside the login session, and Shift held since before the keyboard was opened, read from the kernel. A script and a small program for them are with the OS coordinator, who runs them on the test PC. The program is built (gh-51561608547) and not tried on a keyboard yet.
- 2026-12-24T10:06Z Step 3 begun, as the kit coordinator asked: branch kit/t426-entries, from main with step 2 merged in. Order: the entries and their states in the record, the guard, the words at the end (Ending() on the session's socket, the login service's line, our own SIGTERM), then the question that an app asks. The reading of Shift stays behind one function until the trial on the test PC has answered.
- 2026-12-24T10:07Z The two assumptions of step 3, tried on the test PC: a program of the person's may hold up a shut-down from their user manager and from the session's unit; and a program that opens the keyboard late is still told that Shift is down. Both hold.
- 2026-12-24T10:08Z Step 3: both trials on the test PC hold, run by the OS coordinator. The login service gives the person a delay line for shutdown from their user manager and from a system unit that runs as them; all lines together have 5 s. The kernel says that Shift is down to a program that opens the keyboard afterwards; a machine can list several keyboards, so every one is asked and any counts.
  - Shift counts at a real sign-in only: the permit of the session's unit says which start that is, and every other start reads the word none (T1306, T1317).
- 2026-12-24T10:09Z Step 2 is in the eleventh build (kit/joint-k0) with the renderer's pin that has its patch. One older test of windows opened with --size expected the old words and was brought up to date there. Step 3 begins.
- 2026-12-24T18:03Z Step 3, after the pause of the day: the whole of it compiles, and the compositor's 363 unit tests pass (hosted job gh-51565622694, arm64).
  - The job ended red for two mistakes of the new check, not of the code: its units had names that systemd never gives, so no program counted as an app, and one expectation knew nothing of the guard's file. Both are corrected; the next job runs.
- 2026-12-24T18:27Z Step 2 is on main in 39e005800: an app's window that is opened again is where it was; kit run 51562471688 and desktop run 51562476324, both processors and macOS, and kit run 51640088752 on the tree that landed, read job by job.
  - Step 3 (the apps opened again after a restart) is being built.
- 2026-12-24T18:35Z Step 3 works on the trial branch: the new check `windows_come_back` passes with its 56 cases, four times in a row (gh-51643615200, arm64), with the 363 unit tests, `windows_return` (79) and the linter.
  - The check found one fault of the code: a program started from a terminal counted as the terminal as its first window showed. Repaired.
  - Now each of 55 pieces of the code is taken away once, to see that the check catches it (three hosted jobs). Then the clean commits, the desktop workflow and the report.
- 2026-12-24T19:09Z Step 3: each of 55 pieces of the code was taken away once (gh-51644957567, gh-51644973731, gh-51644989483). 50 were caught.
  - Of the five others one was a fault of the code: an app that names no windows and went just before an end that nobody told did not count as open. Repaired, with a case of its own. Three cases of the check were made sharper; the fifth is a unit test's.
  - These run again now (gh-51650157502).
- 2026-12-24T19:30Z Step 3 is on `kit/t426-entries` at 36a640945, seven commits to be read one at a time, from main with step 2 and the lock (T1360) in it.
  - The permission that the lock reads says whether the person has just signed in; it is read in one place.
  - Two gaps closed on the way: which window had the keyboard is known also behind the lock and while the desktop's own panel has it.
  - All 55 faults are caught now (gh-51650157502); the merged code passes its 370 unit tests and the check's 59 cases, three times (gh-51651361365).
  - The `desktop` workflow runs: 51653003854.
- 2026-12-24T19:34Z Kit coordinator: step 3's code (36a640945) is with an outside reader, and I have read all of it. The second reader's service is not available before 26 December. Findings come in one message.
- 2026-12-24T19:46Z Kit coordinator: step 3 read whole, by me and by an outside reader.
  - The shape stands. Seven points must be repaired before it lands: when the guard's mark may go, a shutdown that is taken back, how long an end may take (the OS allows 30 s, ours waited 10), a bound on windows that come and go fast, Shift at sign-in, a record that is read late, and a slow disk at a clean end.
  - Eight small ones go with them. Five were not taken, with the reason.
  - Its desktop run 51653003854 is red for one thing only: the check's own table of what programs are offered does not have the new protocol yet.
- 2026-12-24T19:49Z Kit coordinator: a check of step 1 on main (windows_return) can fail by chance: it looks at the record while its last write is still under way. Seen once, on arm64, in run 51653505813; the compositor does what it should. Repaired with step 3, which can say when a write is over.
- 2026-12-24T19:50Z Step 3 came back from its first review (kit coordinator and one outside reader): seven points before it lands, eight small ones. None needs a new design. In work.
  - The `desktop` run 51653003854 was red for one thing: the check's own table of what each program is offered does not have the new global. Everything else passed on both types.
- 2026-12-24T20:12Z Step 3's first review is answered in the code (on the trial branch): all seven points, the eight small ones and the three later ones, each with a check or a unit test.
  - It builds, 376 unit tests pass and clippy is clean. The new cases of the check are running, and so is the measurement of what the bus library costs.
  - The library now comes as the portal has it: 45 crates are new to the compositor, and none is new to the image.
- 2026-12-24T21:13Z Step 3: the review's repairs are on the branch as readable commits, with main merged in; the whole desktop check runs now.
  - Before it, on hosted runners: 376 unit tests, 79 cases of the step five times over, and 741 cases of the 14 steps beside it.
  - 86 faults were put in, one at a time, and 85 are caught. The one that is not makes no difference that anybody could see.
  - Main's new rule for an app that shows no token (T1396) met ours in the merge: a window whose app the person has just opened from the shell comes forward, though it is one that comes back. That has its own case.
- 2026-12-24T21:27Z The repairs after the first outside review are read by the coordinator, the code whole: they are right.
  - Still to come: the desktop run on 5bfd6b051, and the second outside reader, which waits for T1487.
- 2026-12-24T21:31Z The desktop run on 5bfd6b051 is read whole by the coordinator (51667960261): every job passes, 6,074 checks on each processor type and none failed, the portal's 415 and the touchpad's 32. Every step of main's last run is there, and the new one, windows_come_back.
  - The step runs with the processor's painter only: nothing in it depends on how a picture is drawn.
  - Step 3 is ready to land but for the second outside reader (T1487).
- 2026-12-24T21:32Z Step 3 is ready to be landed or read again: kit/t426-entries at 5bfd6b051. The desktop check is green on both processor types (run 51667960261, 6,074 checks on each).
  - All findings of the first review are answered; the table is with the coordinator. The library for the login service adds 2.4 MB to the file and about 2 MB of memory.
  - Not shown yet: a real sign-in with Shift held, and the first picture's time with a full record. Both need an image with this code.
  - The second outside reader comes after this. What steps 4 and 5 must know is in the design page.
- 2026-12-24T21:32Z Step 3 is accepted by the coordinator, with the choice made in the merge: a window that comes back, of an app that the person has just opened from the shell, comes forward. It is their own press.
  - 86 faults were put in one at a time, and 85 are caught. The last changes nothing that anybody could see.
  - It lands once the second outside reader has been heard (T1487). Step 4 goes to a new agent after that.
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-24T21:56Z blocked: Step 3 is built and accepted; it lands after the second outside reading, which waits for T1487 (or 26 December). Steps 4 and 5 follow it. The pictures (step 6) wait for the answer on T1139.
- 2026-12-24T22:34Z Step 3 is merged with the fourteenth build (kit/t426-on-n, 53550531c): desktop run 51676955732 on arm64 is read, 6,150 checks, the fourteenth's 6,070 and step 3's 80, no failure. It is ready to land as soon as the second outside reading is settled (T1487).
  - Step 4, the framework's half, has its own task and an agent at work on this branch: T1509.
- 2026-12-24T23:17Z Step 3 had never been through a kit run, and its first one, on step 4's branch (51681437881), found something: a rule of ours said that the compositor uses no library of the bus. Step 3 uses it on purpose, to hear that the machine stops.
  - The rule was meant for apps: none of their processes holds it. It says that now, and is seen red for it. On kit/t426-on-n.
- 2026-12-25T05:32Z Seen on the test PC after a real restart, for the step that starts the apps (step 5) and for T1490: windows did come back at their places, and Files keeps one more saved window row in its own data at each restart (41 there by now).
  - With `restore`, Files shows the rows that the desktop names, and no others. So the old ones neither come back nor go away.
  - Before step 5 lands, Files needs a rule for when such a row is dropped. That is the apps' side, with T1490, once the owner has answered T423.
- 2026-12-26T05:44Z Step 3 is merged with main after the twenty-third build (8877bb58d on kit/t426-on-n).
  - The merge starts from the fourteenth build, which the branch was made on: six places to settle, not 21.
  - It is being compiled, with its own steps, before the second outside reading.
- 2026-12-26T06:03Z Step 3 is merged with today's main and compiles, both lints clean (d1c862e64).
  - Its steps and those it shares files with pass on both painters: 1,083 checks (gh-51904661261), and 329 again after a leftover function was taken out (gh-51905926276).
  - Next: the second outside reading, on this head.
- 2026-12-26T06:22Z The whole desktop check on step 3 and step 4 together, on today's main (7051073c9, arm64, run 51906734279), read by the coordinator: 7,000 checks, 0 red, 0 not judged. All of main's 210 steps are there; what is more is the new step `windows_come_back` on both painters, 80 checks.
  - One older line reads otherwise on purpose: beside the kept record there is now the guard's file. The framework's run on the same tree is still going.
- 2026-12-26T12:31Z Step 3 has come back from the second readings. Before any repair, one page goes to the coordinator: for each point whether it holds in the source, and whether one function for what the disk is to say removes them by cause instead of one by one.
- 2026-12-26T12:36Z The points of a second outside reading are taken. Several have one cause: what is to be on the disk is worked out in many places. Before a third round of repairs the author says whether one function can replace them.
- 2026-12-26T12:38Z Step 3, points of an outside reading, taken: each was looked up in the source, by reading only. The analysis is with the coordinator, by message.
  - One function that says what the disk should hold now replaces the places that decide it today; the rest are small repairs.
  - Waiting for the coordinator's answer to five questions, among them two changes of a rule on the page. No code is changed before that.
- 2026-12-26T12:42Z The author's answer is agreed: one function says what the disk should hold and what to write next, with a table of states and a walk over sequences of events as its unit test. It replaces about 260 lines spread over three files. The smaller points follow on top of it.
- 2026-12-26T12:43Z Step 3: the coordinator agrees to the one function and to the five answers. Work starts on kit/t426-disk, from the accepted head with today's main merged first. The function with its table comes first, by itself, and is read before the rest.
- 2026-12-26T13:31Z Step 3: the one function is on kit/t426-disk at 51d38240d, with main merged: disk.rs, a table of 35 states, and a walk over every sequence of up to nine events (127,160 states, 5.6 s).
  - Its unit tests pass and clippy is clean on hosted arm64. Nothing asks the function yet.
  - It is with the coordinator to read. The faults put into it run on the build machine.
- 2026-12-26T13:32Z Step 3: the function that decides what is written for a restart (51d38240d) is read by the coordinator and accepted, with four small points for the next commit. That commit puts the ends and the thread on top of it; then a second reading from outside.
- 2026-12-26T14:06Z Step 3: the function of the disk is accepted (51d38240d), and the wiring is on it (3ddeecddf, pushed).
  - Faults of the function put in one at a time on the build machine: the six that no test saw are answered.
  - Four are gone with the code that they were in: a mark was written before a due record, and nothing needed that. The other two have a case of their own now.
  - Found on the way, by a case of the check: what the desktop's program is told could wait for the next event of the loop. It is sent at once now.
  - The small repairs are two commits, compiled and being checked.
- 2026-12-26T14:19Z Step 3: the small repairs are pushed, the head is de94dcd3d on kit/t426-disk, four commits.
  - Hosted arm64 (a trial): 407 unit tests, windows_come_back 98, windows_return 79, sandboxed 40, clippy clean.
  - All 58 faults of the rules are caught, one at a time. Those of the wiring (38) are running.
  - Next: the coordinator reads, then the second outside reading.
- 2026-12-26T15:06Z Step 3: the head for the second reading is d71b85a88 on kit/t426-disk.
  - 38 faults were put into the wiring, one at a time: 33 were caught at once.
  - For the other five there is one commit: three new or changed cases, one case that fails with its sentence and not by falling over, and one condition taken away that nothing needed.
  - Hosted arm64 (a trial): 407 unit tests, windows_come_back 100, windows_return 79, sandboxed 40, clippy clean.
  - Next: the coordinator starts the second reading. main is merged on the coordinator's word.
- 2026-12-26T15:27Z Step 3: the second reading is done, one reader of ours and one from outside. I held each point against the source.
  - What is to be repaired is with the agent, most of it a line or two; some rare cases become lines under Limits on the page. It is the last round before main is merged in and the whole checks run.
- 2026-12-26T15:36Z Step 3: the points of the second reading are in, 15 to repair, and I am at them. Then main is merged as a commit of its own, a hosted trial on both architectures, and the head goes to the coordinator.
- 2026-12-26T17:17Z Step 3: the last repairs are read and accepted, no third reading. They stand on kit/joint-hh-2 with the apps' half (T1509), Files' own (T1684) and sleep (T1552); trials are running. One check is red on x86_64 only, the case of a start that ends before any app was started: being repeated and looked at before the whole runs.
- 2026-12-26T17:30Z Step 3: the red check on x86_64 is repaired (f8f8413db). It waited fixed times, and its files lay on a disk that was slow that day; nothing in the compositor changed. The whole check six times in a row on each processor type: 105 of 105 each time (gh-51981345388, gh-51981358562).
- 2026-12-26T17:31Z Step 3, the last round: the points of the second reading are taken; head f8f8413db on kit/t426-disk, with main merged.
  - Trials on that head, arm64 (gh-51981345388) and x86_64 (gh-51981358562): 446 unit tests, the windows that come back six times in a row, windows_return, sandboxed and the linter, all green.
  - The check had a hole: it never read what the compositor tells the service manager, so late cases judged less than they said. It is read now, and an end that needs a kill fails.
  - Not checked: the whole check and a desktop run on this head, and a real session. It is with the coordinator.
- 2026-12-26T18:01Z Step 3 (windows come back at the next sign-in) and step 4 (our own apps, T1509) are on main with the thirtieth build (4f3325d13).
  - Left here: the showing on a real start with two apps, several windows and a draft, and with a screen that is missing. It needs an image with this build, and Files with several windows (T1709).
- 2026-12-26T18:24Z Main's desktop run on the thirtieth build (51986543689) is red in one part of eight, on x86_64: twice a window came back at an older place, or as a new one, after the desktop was started again. The same step is green in the seven other places and was in the branch's whole run.
  - Read in the code: at a start the desktop writes its small safety file first and reads the record of windows after it, and waits 100 ms at most for both. On a disk that stalls longer, an app that opens in that time is taken for a new one, and its windows lose their places.
  - A control comes first. Then the places are given as soon as they are read. It goes into the next build.
- 2026-12-26T18:25Z Main's desktop run on 4f3325d13 is red in x86_64, windows_return on pixman: the second start did not have the record within the 100 ms of its first picture, and an app that asked for its session then was told a new one.
  - The record is read after the guard's file is written and synced, so a disk that stalls there holds the places up too. Repair on kit/t1739-service-manager: the places are given as they are read, before the guard is written, and an app that asks before that waits for its answer.
- 2026-12-26T18:56Z The late record (red on main in windows_return): repaired in 6fb967d28 on kit/t1739-service-manager, pushed with T1739 as 68896e4aa.
  - The control: with the old order and 400 ms on the guard's first write alone, the check gives the same two red lines.
  - The places are given as soon as they are read. What comes back by itself waits for the guard, as before.
  - An app that names its session before that has its answer once they are read, after 5 s at the most, and keeps its id.
  - Eight faults put in one at a time are each red. One case did not test what it said (its window was not held yet); it waits for that now.
  - Hosted trials of the head on both architectures are running.
- 2026-12-26T19:09Z The repair for a record that is read late is in the next build's tree. Its control: main's code with the guard's first write slowed by 400 ms gives the very two lines that were red on main. With the repair, 85 of 85 three times in a row on both processor types, and eight faults put in by hand each red for its own line.
  - An app that names a window's id before the places are read has its answer once they are, after 5 s at the most, and keeps the id.
- 2026-12-26T19:23Z Seen on the image for the first time, by the base's coordinator's session tests of the image that holds the thirtieth build: Files was open at the sign-out and came back in the next session, with the same row and the same placement. The tests' four red lines were expectations of the time before this change; they are put right on the base's branch.
  - Still open: the showing on a real start with two apps, several windows, a draft and a missing screen.
- 2026-12-26T20:25Z On main (186cef199): where the windows were is had as soon as it is read, and an app that asks before that waits for its answer. So an app is not taken for a new one on a slow disk.
- 2026-12-26T22:03Z On the test PC with the thirtieth build: a Files window comes back over a sign-out at its moved place and in its folder, three times of three. A session ended by a command within a minute of a restore counts as an end nobody told, as designed; then the windows are only offered, and nothing on the screen shows the offer yet.
- 2026-12-26T22:15Z Correction to the test PC's reading: Files starts with every session by its own unit, and then asks for its windows. So the trial shows that a window comes back at its place and in its folder when its app starts. That the desktop starts the apps of the last session is not built yet; Kit has a task for it.
- 2026-12-26T23:08Z For the trial on an image, from the apps' review of T1806: Files as the base starts it, already running when the desktop reads its list; Files opened by hand at the very start of the session; Shift held with Files running. In each: no window twice, none raised over what the person does, none at Home that was not asked for.
- 2026-12-27T03:20Z The owner's answer on the pictures has reached step 6 (T1139, 2026-12-27; the page is changed in 884d2c4c8). Steps 1 to 5 are not touched by it.
  - Pictures only as the computer shuts down or restarts, in the person's cache folder, read and emptied at the next sign-in. Browsers and password managers have the frame alone.
  - To measure before anything else of step 6: the copy of all windows out of the graphics card, since it has to fit into the end's one second.
  - Found by T1139's agent: Firefox 162 names its private window and never asks for it back, so a frame would stand in its place for up to 60 s.
  - Proposed for that, not built: 10 s after the start, where the page has the frame go behind the open windows, it goes altogether if its app has brought back another window by then. The entry stays for its 60 s, so a window that comes late is still at its place, in its order, and raises nothing.
- 2026-12-27T03:21Z The coordinator's word on step 6 (#12700): the rule for a frame that its app does not ask back goes on the page as proposed; the measurement starts now, as a trial with nothing for main; then taking and emptying; the drawing waits for its design round. A sign-out stays without pictures. The setting, the box and the offer of step 5: not now.
- 2026-12-27T03:28Z Step 6's measurement: the program and its pack are written (kit/t426-picture-cost, a trial, nothing for main) and work on a hosted runner (gh-52050251874), which has no graphics card.
  - It times the copy, the packing and the writing with its sync apart, for 1, 5 and 20 windows, the copies all at once and one after the other, and then all of it as it would be built.
  - Both packs are being made, for x86_64 and arm64. The figures that count come from the test PC and a Mac, by message.
  - The page has the rule for a frame that its app does not ask back, and that a sign-out leaves no pictures: kit/t426-frame-page (c7f72f64d), for the coordinator to take.
- 2026-12-27T03:34Z Step 6's measurement: both packs are made and tried (gh-52050663581 for x86_64, gh-52050655950 for arm64): each runs to its end in two minutes and leaves nothing behind. They are with the coordinator, who asks for the runs on the real machines.
  - Already seen: 20 windows full of photographs, the worst case, are 92 MB to write; 20 windows of text are 3 MB.
- 2026-12-27T03:40Z Step 6: PNG beside zstd 1, on both hosted types (gh-52051440788, gh-52051446970).
  - A photograph's half-size window: PNG with the filter up 2.76 MB in 7 to 9 ms, zstd 4.57 MB in 7 to 9 ms.
  - A window of text: PNG 0.67 MB in 2 ms, zstd 0.14 MB in 3 to 4 ms.
  - Taken: PNG, fast, filter up. The worst case is the smaller one, and it needs no new dependency (the library is here already).
  - Now: the module that empties the folder at the start, on kit/t426-pictures.
- 2026-12-27T03:47Z Step 6: the module that empties and reads the pictures' file is written (kit/t426-pictures), with unit tests and five cases in windows_come_back.
  - One file for all pictures, as the figures of a real disk say. It is unlinked before it is read, and before any app is started.
  - Its first hosted run is under way (gh-52052614940), with 15 faults put in one at a time.
- 2026-12-27T04:00Z Step 6, on kit/t426-pictures (nothing for main before the pictures are drawn):
  - Telling a shutdown from a sign-out is written, and the taking too: the open windows at half size, copied at once, packed on four threads, one file with one sync.
  - gh-52053294553: it builds, 43 unit tests pass, windows_come_back had 84 passed before a slip in the check itself stopped it. The new step windows_pictured had its windows name no app; repaired, running again as gh-52053868018.
  - gh-52052614940 (the emptying, with its faults) runs still.
- 2026-12-27T04:22Z Step 6, the pictures without their drawing (kit/t426-pictures): the first hosted run of all three parts was red (gh-52053868018), the next is green (gh-52054770984).
  - The red one was the check's own slip: its first window had the keyboard, so the one opened after it stood behind it and not in front; and its fill needs the material's version 2. The sources did not change between the two.
  - Green: 43 unit tests, windows_come_back 126 of 126, windows_pictured 11 of 11 on each painter, clippy clean.
  - Now running: the 39 faults of the emptying, the kind of end and the taking, in two hosted jobs (gh-52056192232, gh-52056201563).
- 2026-12-27T04:50Z Step 6, the faults: 37 of 39 are found by a check (gh-52056192232, gh-52056201563). The two that were not are weak checks, repaired now:
  - The longest side of a picture: the unit test took its number from the source. It names it now.
  - The end of the wait: with two pictures on a slow disk the writing was over before the bound of the check. There are three now.
  - The packing goes by the number of windows, as the coordinator asked: one thread for one or two, four for more.
  - The first two of the three commits were built and checked each by itself, green (gh-52056316358).
  - Now running: the whole check again on the changed tree, with those faults and one for the threads.
- 2026-12-27T05:12Z Step 6 without its drawing is built, on kit/t426-pictures (016846fcb, three commits). Not for main before the drawing is there.
  - The commits: the emptying at the start (583574a35), a shutdown told from a sign-out (343c97e6f), the taking and writing (016846fcb).
  - Checked on the last tree: 44 unit tests, windows_pictured four times on each painter, clippy clean (gh-52060041157). windows_come_back passed 126 of 126 one small change earlier (gh-52059026189).
  - All 39 faults and two new ones are found by a check.
  - One run on gles was red by the check's own slow disk, which went on for pictures that were called off. Repaired, with a fault of its own.
  - Not checked: a real card, a real shutdown, and x86_64. Nothing draws a picture, and the desktop's program does not yet say which apps may be pictured.
- 2026-12-27T05:17Z Step 6 is accepted by the coordinator with the page's changes; the branch waits for the drawing. The drawing's design round comes after the owner's answer on T1139.
  - An app known only by its unit can have pictures. A check is being added that a window which calls itself another app is judged by where its program runs (gh-52061790790).
  - Next is the desktop program's side: which apps may be pictured. The plan is with the coordinator: the helper that reads the launcher files marks the apps, with a list of ours beside it, and the desktop's program sends the word for each.
- 2026-12-27T05:33Z Step 6, which apps may be pictured: written on kit/t426-pictures, first hosted jobs running.
  - The helper reads it from the launcher files and our list (18 ids, counted again in Flathub's public list of 2026-12-27; the page names each).
  - The desktop's program tells the compositor on or off for each app, and only a compositor that says it keeps pictures.
  - The check for 'where a program runs, not what its window says' is repaired: it used the record of the part before it.
- 2026-12-27T05:41Z Step 6: which apps may be pictured is on kit/t426-pictures (5534eb4f3, 208bd9e91), not for main before the drawing.
  - Green on hosted arm64: the compositor's checks with their two faults, the helper's 69 lines, the package, the feed and the desktop's program with nine faults.
  - Running: the helper's faults, and the whole program under the compositor.
- 2026-12-27T05:55Z Step 6: main is merged into kit/t426-pictures (cc8f577e6).
  - The helper's 13 faults are all red, clippy clean (gh-52064161091).
  - The whole program under the compositor was not judged: its job had no native module. It is built in the job now, and the merged tree is checked beside it (gh-52065509025, gh-52065517420).
- 2026-12-27T06:09Z Step 6: which apps may be pictured is built and checked, kit/t426-pictures at cc8f577e6, main merged; not for main before the drawing.
  - Hosted arm64, all green: the compositor's checks, the helper's, the package's, and the whole program under the compositor (gh-52065517420, gh-52065509025). 25 faults, all red.
  - Not checked: x86_64, a real card, a real shutdown, the whole workflows.
  - With the coordinator: whether apps that hold digital money go on our list too. Then it waits for the owner's answer on the mark (T1139) and the drawing's design round.
- 2026-12-27T06:09Z Step 6: accepted as built by the coordinator, kept off main until the drawing.
  - Apps that hold digital money stay off the list for now; the coordinator asks the owner with the drawing's round. Apps that only make passwords stay off.
  - Waiting for the owner's answer on the mark (T1139). When the next joint landing is on main, main is merged into kit/t426-pictures once, with no run.
- 2026-12-27T07:09Z Step 6: main with the 38th desktop version (0a4ee3a16) is merged into kit/t426-pictures, no run, as asked.
  - Two small conflicts beside T629's row of desktops: the comment on the list of open windows, and the list of the compositor's checks. Both sides are kept.
  - The merged tree is not compiled or checked yet; that comes with the next work on the branch.
  - By reading: the pictures go through the same list of windows as the record, so windows on every desktop are pictured, those in sight first. No check covers a second desktop yet.
- 2026-12-27T21:40Z blocked: Steps 3 and 4 are on main. Step 6 waits for T1139's answer and the drawing's round; the return after a restart is still to be shown on the image.
- 2027-01-02T09:07Z The check of windows that come back failed once on main (arm64, run 53272871239): it read the answer before it had come. The check now waits for the answer's last word.
  - Ten repeats, five at a time, on arm64: 1330 pass, none fail. The old check passed ten such rounds too, so the repeats show that nothing broke, not that the rare failure is gone.
  - A first repair, in the test's program, was wrong and is not used.
  - It lands with the next join (9138772aab).
- 2027-01-02T10:20Z The check's repair is on main with desktop 99 (8cc0762e0b).
