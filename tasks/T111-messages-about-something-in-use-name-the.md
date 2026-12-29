---
id: T111
title: An app's "in use" error: the shell draws the message and names the holder (D88)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-18
updated: 2026-12-29T18:39Z
---

## Goal

D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."

The owner, 2026-12-28, on removable disks (T2036): "When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after".

The principle, and how the system finds who holds a thing, are the base system's (T113). An app is never told who the holder is (D173): the system names it, in its own dialogs.

**First case: a disk that cannot be ejected yet.** Agreed with the apps coordinator on 2026-12-29, in place of what was agreed the day before:
- Files hands over the disk and "eject", as before, and says nothing of its own when the disk is busy. It keeps its own words for the other ends.
- The desktop follows the disk service and, for an eject the person asked for, its own dialog names who is using the disk: "“Atlas” can't be ejected yet. Photos is using it." with Show Photos, Quit and Eject, and Cancel. With several apps it is a short list.
- Quitting is the ordinary asking of an app's windows to close. An app with unsaved work comes forward with its question. If the person says no there, the dialog comes back and nothing is ejected without another press.
- No app is ended by force, and an app with no window is left running and named. Offering force for an app that does not answer is a question for the owner.
- Programs of the system that only read the disk let go before anybody is named.

The dialog's look goes to the owner (its pictures are of 2026-12-29).

**Then the other cases**, as proposed in specs/32-guarantees-base-system.md, section 1.2: a file, a port or a device. The framework's error dialog hands the target to our portal backend, the backend finds the holder, and the shell draws the message. The app learns only that the message was shown and what the person chose.

## Done when

- [x] How the holder is found is there to build on (T113).
- [ ] The framework's error dialog hands a file, a port or a device that is in use to the portal backend, and the shell's message names the holder; a check holds a case of each, and that the app is not told the name.
- [ ] The desktop's own messages (file manager, eject, settings) never say that something is in use without the name; a check reads every such message.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:25Z The owner, 2026-12-17: "For D88, I meant this more as an OS principle than a kit principle." The principle and the system's answer to who holds a thing go to the OS coordinator (T113).
  - This task is narrowed to kit's part: the framework's way to ask who holds a file, a port or a device, and its standard error dialog saying it, built on what the base system provides;
  - the first Done-when item (the design put to the owner) moves to T113.
- 2026-12-18T00:26Z The same holds for the other guarantees (D84 to D87): handed to the OS coordinator as T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, 2026-12-18): apps learn no more about who holds a thing than Linux allows today; the system knows and names the holder in its own errors and dialogs.
  - So the framework gets no app-facing call for "who holds this": the message naming the holder is the system's to show.
- 2026-12-23T19:35Z reworded the goal; it was:
  - D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."
  - First a design put to the owner (Q203):
  - the cases (a file or folder that cannot be moved, deleted or ejected; a network port; a device such as the camera, the microphone or a disk; a lock on a document),
  - how the system finds the holder and maps it to an app the user knows (apps run in containers, so a process belongs to an app; the base system's part, agreed with the OS coordinator),
  - what the message offers besides the name (show the app, quit it, try again),
  - what is said when the holder is the system itself or cannot be found,
  - and how an app built with the framework gets the same answer for its own error messages (an interface that returns who holds a thing, so that the framework's dialogs can say it).
  - For when the shell and the file manager are built; the design can come earlier.
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: A design put to the owner (Q203), agreed with the OS coordinator where it touches how the holder of a file, a port or a device is found.
- 2026-12-23T19:35Z reworded item 2 of 'Done when'; it was: The framework has a way to ask who holds a file, a port or a device, and its standard error dialog names the app; a check holds a case of each.
- 2026-12-23T19:35Z reworded the title; it was: Messages about something in use name the app that holds it (D88)
- 2026-12-23T19:36Z reworded the title; it was: "In use" errors of an app: the shell draws the message and names the holder (D88)
- 2026-12-28T06:57Z reworded the goal; it was:
  - D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."
  - The principle, and how the system finds who holds a thing, are the OS coordinator's (T113). An app is never told who the holder is (D173): the system names it, in its own errors and dialogs.
  - So what is left here is one small piece, as proposed in specs/32-guarantees-base-system.md, section 1.2:
  - the framework's error dialog does not draw such a message itself. It hands the target, as the app sees it (a path, a port), to our portal backend;
  - the backend finds the holder, and the shell draws the message with its name, or with the plain words for a part of the system;
  - the app learns only that the message was shown and what the user chose (try again, cancel).
  - It waits for T113: finding the holder was built there as a service, which is parked and comes back as a library.
- 2026-12-28T06:57Z The disk that cannot be ejected is the first case, agreed with the apps' and the base's coordinators; the text says what is handed over, the three results and what a cancel does. It waits for T2305.
- 2026-12-28T08:30Z Agreed with Apps and OS on 2026-12-28, for the look that goes to the owner:
  - A drive that another person of this computer uses too: the dialog names that person, leaves their work alone, and offers nothing against their apps (D456).
  - Apps that were given a file on the drive and still run are named as a warning, not as a refusal: such an app may still have it open, and a later save could fail. Cancel, and an explicit choice to go on.
  - Cancel sends no eject, and a save after it still works.
- 2026-12-29T00:38Z assigned: t111-disk-in-use
- 2026-12-29T00:38Z Begun: the first case, a disk that cannot be ejected yet. The other person's name comes from the disk service (held_by); the app's name comes from a library of the base that runs in the desktop's own helper, agreed on 2026-12-29. A working version goes to main with what the goal says; its look stays open for the owner.
- 2026-12-29T00:39Z started
- 2026-12-29T00:40Z Read the disk service, the desktop's dialogs and the compositor's closing. The flow is written on a page for the coordinator. Found: the desktop has no ordinary Quit for one app yet; only Force Quit, and the closing of all windows before a session ends. Next: the dialog with its canvas entries.
- 2026-12-29T01:02Z Flow, dialog and the quit word are on kit/t111-disk-in-use (330ae20f17..58ec542bb5).
  - Pictures of the twelve cases looked at, light and dark (job gh-52419297202).
  - Unit tests of the flow pass here (45 in apps/shell-questions, 2 for the look's line).
  - First compositor run (gh-52419682013) was red: clippy, and the step's apps did not say their ids. Repaired; running again (gh-52421774895), with the behaviour check and its faults (gh-52421789743).
  - The helper's part (kit-system holders) waits for the crate rouge-who on a pushed branch.
- 2026-12-29T01:58Z Read by t2200-system-menu (8aa0a6f36d, the compositor's part): two things to repair before it joins. A line that names many apps passes the feed's 512 bytes, which ends the desktop's side for writing; and an end that begins drops the order without taking back what it had asked. Three smaller points and four missing lines of the check are in #17854 or the message after #17853.
- 2026-12-29T01:58Z The reading named in the line before is message #17857.
- 2026-12-29T01:58Z Read by a second agent before the join: two faults and three smaller points, all to be repaired. An order to quit names its sender, the disk's notice or the dock, so that one never takes back the other's.
- 2026-12-29T01:59Z Two more cases from the apps' coordinator, both to be repaired before the join.
  - An app that holds a disk and has no window is never ended by force: it may still be writing. It is asked where it can be, else it runs on and the notice offers Try Again.
  - Cancel in an app's own question about saving ends the order: no eject follows when the window is closed later.
- 2026-12-29T02:13Z kit/t111-disk-in-use at 4d69c16c85.
  - kit-system takes rouge-who in (merged base/who-library; clippy and 167 tests green, a held folder read end to end, gh-52428707728).
  - Behavior part disk-question: 8 checks, each seen red with its fault; clean 8/0 twice (gh-52429117498).
  - The part questions is red in 2 of 50 on the base a7523272a3 as well: the desktop calls Uses of com.rougeos.Permissions, which that check's stand-in does not expect (not T111's).
  - t2200-system-menu read the compositor's part; their findings repaired in 4d69c16c85, checks running.
- 2026-12-29T02:14Z Second reading by t2200-system-menu (8aa0a6f36d..4d69c16c85, code only, nothing run): what is in it is right.
  - Not in it yet, of what was decided: an order not taken is answered, an order names its sender, a limit on the number of apps that can be reached, no app ended by force, Cancel in an app's own question ends the order, and four lines of the check.
  - Found for the Cancel case: the compositor's order forgets a window as its question comes up, so it cannot see how it was answered; Save looks like Cancel until the app has written; and the notice ejects by itself once the holders let go, also after a Cancel.
- 2026-12-29T02:32Z reworded the goal; it was:
  - D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."
  - The owner, 2026-12-28, on removable disks (T2036): "When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after".
  - The principle, and how the system finds who holds a thing, are the base system's (T113). An app is never told who the holder is (D173): the system names it, in its own dialogs.
  - **First case: a disk that cannot be ejected yet.** Agreed with the apps' and the base's coordinators on 2026-12-28:
  - Files hands over the disk and "eject", and nothing else.
  - It learns one of three results: ejected; not ejected, because the person stopped; failed.
  - The desktop's own dialog names the app: "“Atlas” can't be ejected yet. Photos is using it." with Show Photos, Quit and Eject, and Cancel. With several apps it is a short list with Quit All and Eject.
  - Quitting is the ordinary asking to close. An app with unsaved work comes to the front with its question, and the eject waits. If the person presses Cancel there, also in that app's save dialog, the whole thing stops, and nothing is tried again by itself.
  - No app is ended by force. Offering that for an app that does not answer is a question for the owner, and comes with the dialog.
  - Programs of the system that only read the disk let go before anybody is named.
  - It waits for the base's proposal on what is known of a disk in use (T2305). The dialog's look goes to the owner with that proposal, not before.
  - **Then the other cases**, as proposed in specs/32-guarantees-base-system.md, section 1.2: a file, a port or a device. The framework's error dialog hands the target to our portal backend, the backend finds the holder, and the shell draws the message. The app learns only that the message was shown and what the person chose.
- 2026-12-29T02:34Z Third reading by t2200-system-menu (4d69c16c85..8f4e9c23c7, code only, nothing run). All that was decided is in it.
  - To repair before it joins: with two orders standing and a dialog up, a list in the compositor grows without end; and an end that begins takes the orders back without telling the notice, which then waits for ever.
  - Also: the dialog says that something uses the disk when nobody does any more, and four small points. All in the message of this hour to t111-disk-in-use and kit-coordinator.
- 2026-12-29T02:44Z Fourth reading by t2200-system-menu (8f4e9c23c7..07d684f51f, code only, nothing run): the points of the third are repaired, and no new fault was found in the compositor's part.
  - Left: a check that was taken out of closing.py without a word (an app asked once is left alone afterward), Not Now beside Eject, a canvas entry for a disk that nothing uses any more, and the merge with the 68th before the hand-in.
- 2026-12-29T03:18Z kit/t111-disk-in-use at d66127f023 (merged with kit/joint-69). Since 4d69c16c85: nothing is stopped by force; an order to quit says who gave it; a window that stays gives the dialog back; 'Nothing is using “Disk” any more.' with Eject and Not Now. Behaviour run gh-52435248058: disk-question 9/0 twice, the new fault caught. Running on the merged head: gh-52439817836, gh-52439838689 (arm64), gh-52439860708, gh-52439882623 (x86_64); compositor faults gh-52435278591.
- 2026-12-29T03:29Z Read whole by the coordinator and joined into the desktop's 69th build. arm64 is green twice, and the compositor's faults are caught; x86_64 still runs.
- 2026-12-29T04:16Z Compositor check repaired (b37e7f81c9, closing.py alone): gh-52441240728 (arm64) and gh-52441262101 (x86_64), clean 40/0 pixman and 39/0 gles, three faults red. A later dialog of an answered app takes the keyboard with no order too, so nothing to repair. The run at d66127f023 had 4 red lines in that step although the job read 'passed'. Told the coordinator to join b37e7f81c9.
- 2026-12-29T04:18Z Read again by t2200-system-menu from 07d684f51f to b37e7f81c9: closing.rs and apps.rs did not change, and the check that was lost is back. Code read only, nothing run. One question on that check is with t111-disk-in-use: whether its later dialog really stands without the keyboard.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T04:51Z assigned: t111-copy-case
- 2026-12-29T04:52Z Copy case red: hosted job gh-52452032714 writes the dialog's words with their times. Reading of the check: its stand-in gives the disk no name, so the dialog cannot say 'Atlas'; the pulled-out case counts the eject of the case before.
- 2026-12-29T05:46Z kit/t111-disk-in-use at 047707279a: the two red lines were the check's own (no disk name in its stand-in; an eject of the case before counted), the dialog is right. disk-question 11/0 five times on arm64 (gh-52456602206) and once on x86_64 (gh-52456608697); the three faults each seen red on the Files copy line. For the coordinator to read and join.
- 2026-12-29T05:46Z The check's two cases for Files are green on both processors (five rounds on arm64) and in kit/joint-70. Both red lines were the check's own: its stand-in gave the disk no name.
  - Three faults put back turn the lines red.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T06:04Z checked: How the holder is found is there to build on (T113).
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T10:36Z assigned: t111-in-use-next
- 2026-12-29T10:40Z Part 1, read in the code: yes, it could eject after a no (window closed by hand before the 5 s or 30 s). Repaired at 61691a4eab: the compositor tells the disk's order of the person's first press that is not on an app's dialog, and the desktop then asks before it ejects. An eject that did nothing now gives the dialog back. Hosted jobs running: gh-52503031387, gh-52503043581 (arm64), gh-52503055139, gh-52503066152 (x86_64).
- 2026-12-29T11:53Z Checked at 87a9320a1a: disk-question 14/0 three times on arm64 (gh-52512219550), twice on x86_64 (gh-52512230734); faults 'press not told' and 'dialog press counts' each seen red. Compositor closing step pixman 73/0, gles 72/0 on both (gh-52503043581, gh-52503066152). For the coordinator to read and join; not on main.
- 2026-12-29T11:54Z Read by the coordinator and accepted for the 72nd build (kit/t111-in-use-next, 87a9320a1a).
  - What was wrong: a person says no in an app's own question, closes the window by hand a moment later, and the disk was ejected all the same. Now nothing is ejected by itself once the person has pressed anything outside a save dialog, or once a window stayed; the dialog says that nothing uses the disk any more and offers Eject.
  - What it costs: an app that asks inside its window needs one more press on Eject, even after Save, as an answer there cannot be told from any other press.
  - Left of the task: files, ports and devices in use, and a trial with a real app and a real disk.
- 2026-12-29T11:54Z assigned: kit-coordinator
- 2026-12-29T14:08Z The question about a disk in use names its app on main now (72nd, 5d1470103d). Left: files, ports and devices in the framework's own error dialog.
- 2026-12-29T15:00Z The trial with real disks (T2031, stage B) ran on the desktop's 71st version. It saw a disk ejected although the person had said no in the app's question and closed the window by hand: that is the fault repaired in the 72nd. To be seen again on image 28. A second finding, the app's question behind Files, is T2630.
- 2026-12-29T18:38Z Tried on image 28 by the Apps coordinator, in a virtual machine on arm64 (T2031): the fault of the trial before is gone.
  - After Cancel in the app's question and its window closed by hand, twice, no new eject was asked and the disk stayed mounted for 45 seconds. The desktop said that nothing uses it any more, and waited.
  - Left: files, ports and devices in the framework's own error dialog.
- 2026-12-29T18:39Z Correction: the trial on image 28 was run by the OS coordinator's side; the Apps coordinator read its pictures, times, journal and disk events.
