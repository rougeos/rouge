---
id: T2305
title: External disks: safe to pull out without ejecting, and who still uses one
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
blocked: Left: a real stick pulled out at the test PC, the cost for one large file, and the dialog that names the app.
parent: T2034
---

## Goal

A person can see whether a USB drive may be pulled out, mostly without ejecting it, and is told by name what still uses it when it may not.

The owner, 2026-12-28, in T2036: "Removable drives are a pain for users to use in Windows/MacOS because it's not clear when they need to eject or not, and when they try to, their often told that "some mysterious program" is using the drive. We need to solve ALL of these:"

- "Have some indicator of whether the drive is in use or not, and whether it's safe to unplug (without ejecting potentially)."
- "When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after."
- "Do some research to better understand user frustrations so that we can properly solve this age old problem."

Files draws it and Apps does the research (T2036). This task is what the system's disk service has to give for it (T2034). Today it says that a volume is busy and not by whom, and it calls a drive safe only after an eject.

First a design with a trial, at most one page: when a drive at rest can honestly be called safe, on each file system that we open, and what it costs in speed.

## Done when

- [x] A drive that nothing is writing to is brought to a state on its own, within seconds, in which pulling it out loses nothing and leaves its file system clean; shown for FAT, exFAT, NTFS and a Linux file system by pulling a virtual stick at that moment
- [ ] The service says for each drive: safe to pull out, being written to, or in use, and by which app or program, with the name a person knows
- [ ] What it costs in speed is measured: many small files and one large one, with and without it
- [ ] An app that holds the drive can be asked to close, and the eject goes on after it; nothing is ended without the person's yes, and what an app has not saved is said first
- [x] The interface is agreed with Apps and Kit before it is built; read by both outside readers before it merges

## Log

- 2026-12-28T06:09Z started
- 2026-12-28T06:09Z Begun with the design and its trial; nothing is built into the service yet
  - Read first: the library on who holds a thing (T113, parked on base/who) and the rule that a message names the app (D88)
  - Next: a virtual stick pulled out at rest, for FAT, exFAT, NTFS and a Linux file system
- 2026-12-28T06:12Z From Apps' research into what people report on other systems, taken as requirements for the design:
  - Previews, folder watchers and search give way first, and never reopen a drive behind a notice that it is safe.
  - Writing that is being finished, work that is open, and "not known" are told apart.
  - "Safe" is said of the whole drive, and withdrawn before a new use begins, other signed-in people included.
  - After an app has quit in the ordinary way the eject is tried again on the same drive only; a cancelled save stops it.
  - Names and the question to quit are in the desktop's own dialog, not in Files (D173).
- 2026-12-28T06:18Z First answer, asked by Apps: a disk that nobody has opened may be pulled out
  - A stick with eight partitions (FAT, exFAT, ext4, Btrfs, XFS, an encrypted one, swap, NTFS) stayed plugged in for a minute with nobody opening it: nothing was written, and every byte is the same afterwards
  - Two programs asked for two volumes of one disk at the same moment, thirty times: the file had called the disk in use before each of the 60 openings
  - The file has no word for it yet: closed volumes alone do not say it (an eject may have failed before)
- 2026-12-28T06:20Z A drive that nobody opened can be pulled out: shown by reading it back, byte for byte the same after a minute in the port
  - Decided by the coordinator: the word for the whole drive (safe, not safe now, not known) lands first and alone; the rest of this task then makes it true more often
  - The form of that word is with the coordinator, to be agreed with Kit and Apps; nothing is built before
  - Beside it, the measuring for the page goes on
- 2026-12-28T06:30Z The first piece is a word for each disk, "can be taken out now": safe, not safe, not known. Its form is with Apps and Kit. It is built once they have agreed.
  - Safe is said only while nothing on the disk is open and everything is written, and it is taken back before anything is opened.
  - After an eject or an opening that failed it is not known, and never shown as safe.
- 2026-12-28T06:32Z Apps has agreed to the form of the word. Kit's answer is awaited. Apps asks that the trial also measures an opening by another app, and the switch back to a desktop that was behind.
- 2026-12-28T06:32Z Pulling a virtual stick without an eject, so far (200 small files and one of 40 MiB just written)
  - exFAT, five seconds later: every file is missing, and the check of the stick finds nothing wrong
  - NTFS, five seconds later: every file is missing, and the check calls the stick damaged
  - FAT: every file is there, but the stick is marked as not closed properly
  - Closed first, as at an eject: FAT and exFAT have everything and are clean
  - Apps has agreed to the word for the whole drive; Kit's answer is awaited, and nothing is pushed before
- 2026-12-28T06:35Z Kit and Apps have agreed to the word for the whole drive. It is built on base/disks-at-rest, with a standing check that the file withdraws it before anything is opened
- 2026-12-28T06:53Z The word for a whole disk is built and pushed to base/disks-at-rest (2a40adc4a). Run 52243018643 tries G29 alone.
  - Each disk in a person's file says `safe`, `not_safe` or `not_known`, as Kit and Apps agreed.
  - Tried in a virtual machine on virtual sticks, with the right build and with two wrong ones.
  - The right build gave every wanted answer.
  - A build that calls a disk safe once all its volumes are closed was wrong in each case for it: after an eject that failed (for the same person, for somebody who signs in later, after a new start), after an opening that failed, and after a failed eject of a disk nobody had opened.
  - A build that opens first and writes the file after was wrong where the opening is held for a moment.
  - Unit tests: 64 of 64 on the right build; 24 and 46 of 64 on the wrong ones.
- 2026-12-28T07:34Z Trials for the page, on virtual sticks in a virtual machine:
  - The word in time: of 30 openings by another program than the one that reads, the file was late 0 times. It said `not_safe` before the volume was open, each time.
  - Back at a desktop that was behind while the disk was opened: right 10 of 10 times, never `safe` though open.
  - A volume that the service closes when it is at rest: nothing missing and a clean check on all five kinds tried (FAT, exFAT, NTFS, ext4, Btrfs). One that stays open and is only written out: nothing missing either, but FAT and ext4 are not clean, and nobody hears of the next write in time.
  - A slow stick, 128 MiB at 2 MiB a second, exFAT: the copy says that it has finished at once, with all of it still on its way for 64 seconds. With a limit on what may wait for one disk, the copy ends when the stick has it.
  - Who holds a volume can be found with a person's own rights for an app in a sandbox, one of our apps and an environment. For a part of the system it can only be said that it is one.
- 2026-12-28T07:38Z The page on a drive at rest is accepted by the coordinator and is with Apps and Kit. Seen in trials with virtual sticks:
  - Pulled 5 s after a copy "ended", a stick had lost everything on exFAT, NTFS and ext4, and part on Btrfs. Closed, it lost nothing on any of five file systems.
  - Proposed: the service closes a volume that nobody has used for 5 s, and Files opens it again at the next click.
  - Who uses a drive is found within a few hundredths of a second; the names stay in the desktop's own program.
  - A copy to a slow stick that ends when it is on the stick is a task of its own (T2323).
- 2026-12-28T07:41Z Apps and Kit agree to a drive that closes by itself when nobody uses it. Settled with them:
  - The service says first that a volume is about to rest, so that Files lets go of it; if something else uses it, the rest is given up without a word to anybody.
  - A file that a running app was given keeps the drive open, also while the app has nothing open. So a document that is saved a minute later is saved.
  - The interface's words come first, then the service (OS), the client and the portal's rule (Kit), and Files (Apps).
- 2026-12-28T07:56Z The words of the interface for a drive at rest are settled with Kit and Apps (branch base/disks-rest-words). The first piece's run is right in all but two rows: two sticks with one name are numbered 2 and 3 instead of 1 and 2. That is looked at first.
- 2026-12-28T08:14Z The image test's run 52243018643 was as wanted but for two rows, and those are the test's own: its new steps left disks of the same name in the file, so the next ones had higher numbers. The new steps come later now.
  - A volume that an environment has mounted a second time, tried on five file systems: the disk is never called safe while that mount lives. One case was wrong and is repaired: a stick that can only be read, after a failed eject and a new start of the service.
  - Pushed with the joint branch as 4bc57d4f1; run 52254590571 tries G29 alone.
  - The words for a volume at rest are on a branch of their own, base/disks-rest-words (e7ebf6e73), for both sides to build on.
- 2026-12-28T08:15Z The first piece is read again and accepted: a failed eject is remembered by the service's next process, and a second mount in a developer environment never lets a stick be called safe while it stands. Its test on an image runs (52254590571), and both outside readings of the final commit have begun.
- 2026-12-28T08:20Z Agreed with Kit and Apps: no drive is closed by itself before the desktop's portal holds the drive for each running app that was given a file on it.
  - The hold is Kit's, one for each app and volume, from the grant until the app has ended; with two apps on one drive, the end of one leaves the other's.
  - The eject dialog names a running app that was given a file, before anything is asked of the service. It warns and does not refuse; Cancel leaves everything as it was.
  - The look comes to the owner in Kit's round (T111).
- 2026-12-28T08:28Z The owner said yes on 2026-12-28 to two people using a disk together (D456). It is built after the drive at rest, and before a second sign-in is offered.
- 2026-12-28T08:30Z Agreed with Apps for two people at one disk: when an eject is refused because another person still uses the disk, the desktop names that person, leaves their work alone, and offers nothing that would end their apps.
- 2026-12-28T08:40Z An idle drive is closed only after the person's desktop has said, for that very moment, that no running app was given a file on it (a new call, MayRest). Silence keeps the drive open. Kit's side is asked; Apps asked for the same thing on its own.
  - The joint trial of both halves gets three more cases from Apps, each with an actual save at the end: a file handed over through Open With and not read yet; the desktop's part answering too late, or starting anew; and, on an installed image, a save on the same opening after a refused eject.
  - Both outside readings of the first piece are judged. Their repairs are written and go through the trial and the image test next.
- 2026-12-28T08:42Z Kit agrees to the call MayRest as it is written. Kit builds its half on the branch kit/t2325-portal-holds.
  - One more condition before idle drives are closed: an app of ours that shows a document without keeping it open, as Preview does between pages, has to hold it too. That is Kit's piece 3.
- 2026-12-28T08:45Z The words for a volume at rest have one call more, MayRest: the desktop says that it holds what has to stay open, and without that word nothing is closed. They are on base/disks-rest-words (f6844d662), for both sides to build on.
  - Trials: a document saved after 60 s and after ten minutes arrives when the desktop keeps a handle of its own on each file that it gave to an app. A file handed over at the very moment of the closing: 150 rounds, never closed under it.
  - btrfs on two sticks is not offered any more: the kernel writes to both, and an eject is of one.
  - The repairs to the first piece are committed. They are pushed when the run of the commit before has ended.
- 2026-12-28T09:20Z The service's half of the rest is written, on base/disks-rest-words (not on yet: no program asks for it)
  - A volume that nobody has used for 5 s is closed, only at the desktop's word and only if nothing holds it. Then the disk is `safe`, if all of it is written
  - 85 of 85 unit tests. A new case of the image test fails on a build that does not wait for the word, and passes on ours
  - Tried together with Kit's half in a virtual machine: a save 30 s after the app has let go of its document reached the stick in every case (also with the desktop's part stopped, killed 7 times, with a second app that ended, and after an eject that was refused)
  - When the last app has ended, the stick is safe 7 s later
  - Still being tried: a file that is handed to an app in the very second before the closing
- 2026-12-28T09:33Z Run 52254590571 is green with G29. The repairs after the outside readings are pushed (40ed32a20); run 52266908030 tries them
  - The rest is pushed to base/disks-rest-words (fe517c56c) and not switched on
  - 50 files were handed to an app in the second before a closing, past our file dialog: 41 went well, 8 apps did not start, and 1 app started and its save failed
  - Proposed: whoever hands over a file holds it first, until the desktop's own part does. With the coordinator
- 2026-12-28T09:34Z The repairs after the outside readings are read and accepted (40ed32a20); they land with the eighteenth after their run.
  - The joint trial with the desktop's half: six cases, every save was on the stick when it was pulled out without an eject.
  - One gap: a file handed to an app past the file dialog, in the second before a rest. Of 50 such, 8 apps did not start and one save failed. It is closed before a drive ever rests by itself. The form is proposed to Kit.
  - Decided: a drive rests after a few quiet seconds, and later when it is used again and again, so that the sign does not jump.
- 2026-12-28T09:49Z Settled by the coordinator, and built: a volume that is opened again within half a minute of its rest waits twice as long before the next one, up to half a minute. So the sign does not jump at every picture
  - Settled as a condition for switching the rest on: no file is handed to an app before the desktop's own part holds its volume (Kit's piece). Then the 50 hand-overs are tried again, and all 50 have to go well
- 2026-12-28T09:53Z Kit settled how a file is handed over in the second before a drive closes: the desktop holds the drive before it delivers the file, for "Open with", for dragging and for the file dialog.
  - If the drive closed first, nothing is delivered; the drive is opened again and the file found anew.
  - It is the fourth piece of T2325. Drives do not rest by themselves until it is on main and the joint trial has passed again with it.
- 2026-12-28T10:07Z The run of the repairs has ended green, with the image test for external disks (31 min)
  - The branch with the rest, the kept name (T2331) and the limit for slow sticks (T2323) is pushed, and its run is under way
- 2026-12-28T11:24Z Two people at one disk (D456): the design is written, nothing of it is built. Tried on small image files:
  - A second person gets a folder of their own on the same volume. On FAT every file in it is theirs, and the first person's programs cannot get in
  - The first person signs out and comes back while the second goes on: their folder can be made again
  - On ext4 and Btrfs, disks that keep owners, a plain second folder gives each person what the rights on the disk allow, and nothing private of the other's
  - Next: the coordinator reads the design. It changes the interface, so Files and Kit are asked before anything is built
- 2026-12-28T11:27Z G29 passes in the image with the rest, on f42562693 (run 52272058346): nothing closes without the desktop's word or while a program holds the volume; else the disk is safe, and whole when it is pulled out. The outside readings of 40ed32a20..f42562693 can start
  - Nothing rests for anybody yet. That waits for Kit's hold on files that were given to an app
- 2026-12-28T11:30Z Two people at one disk, decided by the coordinator: on ext4 and Btrfs the rights on the disk decide for both people. Either may eject the disk as long as nothing of the other's holds it, and the other can read who did
  - Files and Kit have the design. Nothing of it is built before both have agreed
- 2026-12-28T11:42Z Both outside readings of the disks that close by themselves are judged. The design stands; one round of repairs.
  - An eject that comes in the middle of such a closing does the last check alone, so that a disk is never called safe and failed at once.
  - A loss that nobody was there to hear of is kept until somebody was told.
- 2026-12-28T11:59Z Both outside readings of the rest are in, and their findings are repaired on base/disks-refused, not pushed yet:
  - An eject, a sign-out or a shut-down that comes in the middle of a rest does the last of it by itself, so the disk is never called failed and safe at once
  - A loss at a rest counts as told only once somebody who is signed in can read it
  - Everything that keeps a volume from its rest is looked at once more right before it is closed
  - 94 unit tests pass. Next: each repair taken out by itself, to see its test fail, then the image test
- 2026-12-28T12:47Z The session is restarted, so the work stops here for now:
  - The repair is committed locally on base/disks-refused (d06c074f5), not pushed: 94 unit tests and the source checks pass
  - Left: three of the repairs still have to be taken out once to see their test fail, and the image test of the commit before (run 52285736142) has to be read
  - After that the change goes to its readers, then to an image test of its own
- 2026-12-28T12:56Z started
- 2026-12-28T12:56Z Taken up again after the restart. First: why the image test of run 52285736142 is red
- 2026-12-28T12:58Z The desktop's coordinator agrees to the part on two people at one disk, as written, with one wish: the list of who else has the disk open is named in the interface file before it is built, with an example of three people.
- 2026-12-28T13:00Z The image test's run 52285736142: one row of G29 is red, and it is the test's own reading, not the eject (that ended as failed, as wanted). Being shown in a virtual machine now
- 2026-12-28T13:00Z Two people at one disk (D456): Kit agrees to the design as written. It is built after the present list, on a branch of its own: first the interface file with its examples, for the coordinator to read, then the code
- 2026-12-28T13:09Z assigned: t2305-disks
- 2026-12-28T13:38Z Both outside readings are done. The part that forgives errors gets smaller, and one place alone writes the records.
  - It comes with the nineteenth image or the one after.
- 2026-12-28T13:46Z Review points are being repaired. First two unit tests for two old, rare faults, to see them fail; then the smaller form of the code.
- 2026-12-28T13:59Z Both tests fail on the present code, as they should. The smaller form is written; its tests run next.
- 2026-12-28T14:17Z The naming rule tried in a virtual machine: names stay complete, the disk is asked nothing at a change, and it is asked again when its number has no link (as after a changed medium). The unit tests of the smaller form run next.
- 2026-12-28T14:50Z The smaller form: 103 unit tests and clippy green. One small rearrangement since then has its own run now, with the build for the virtual machine; it waited for a slot of the shared lock. Then the commit and the diff for the coordinator.
- 2026-12-28T15:12Z All 52 faults put in one by one: 49 are seen by a test, after nine tests or cases were added; three change nothing that can be observed. 105 unit tests green. The rounds with a failing disk end soon.
- 2026-12-28T15:20Z The range is complete and with the coordinator for reading; then one outside reading; then the push. Next: the interface for two people at one disk, as a draft on a branch of its own.
- 2026-12-28T15:23Z The interface for two people at one disk is drafted, with eleven examples: only the interface file and the examples, on a branch of its own, not pushed. It goes to the coordinator before any code.
- 2026-12-28T15:29Z The text for the one outside reading is written. The range was read and approved by the coordinator; the push with an image run comes after that reading.
- 2026-12-28T15:31Z The interface for two people at one disk is approved. Written into the design before the code: how somebody reads once that another person has ejected the disk, and that the account of errors is the disk's and outlives one person's rest. The code begins now, without the part that makes the second view.
- 2026-12-28T15:43Z Two or more people can have one disk open in the service's rules: an opening, a rest and a sign-out for each person, one eject for all, and who asked and who holds it by account name. 116 tests pass. The program that makes the second view is still to come, on a branch of its own.
- 2026-12-28T15:46Z Review points are in for what the service keeps of each disk. Before a repair, its form is looked at again: one state for each disk in place of three things that have to fit together. The rules for several people wait until that stands.
- 2026-12-28T15:58Z A test now walks through every order of the few things that can happen to a disk, up to a length, against a small computer that knows what was lost and what was told. It is run on the code as it is first.
- 2026-12-28T16:11Z The test of every order runs on the code as it is: 54,000 orders of up to three steps, some wrong, as expected from the review points; four steps in parts now. The new form (one word for each disk) is written in a copy and waits for its first run.
- 2026-12-28T16:23Z The new form, one word for each disk, stands in a copy: all 107 tests pass, and the test of every order finds nothing wrong up to three steps (54,000 orders). On the code before it, it finds all the review points, and two more roads of the same kind. Now four and five steps, and each repair taken out by itself.
- 2026-12-28T17:01Z The test of every order is committed on the work branch, switched off for the old code. The new form is in the worktree: 107 tests and clippy pass, nothing wrong in 104,000 orders. Two more gaps found by reading are repaired, and one call that could wait without end has one. Now four steps, and each repair taken out by itself.
- 2026-12-28T17:16Z Four steps found two more kinds, both when a card is changed in the middle of an opening: the new card was called safe for a moment, and what somebody had opened on it could be closed. Both are repaired, and a second loss is in the model. It runs again.
- 2026-12-28T17:51Z The orders of four steps found one more cause, at a card changed during an opening: repaired by keeping everything by the number of the medium. The long runs go to hosted machines from here on.
- 2026-12-28T17:56Z The new form of the records and the repair are committed on base/disks-refused, not pushed: 108 tests, clippy and the source checks are green. The range goes to the coordinator; the long runs follow on hosted machines.
- 2026-12-28T17:58Z Pushed: base/disks-refused at d9514e00b. All orders of four steps and 61 faults put in on purpose run on seven hosted machines now.
- 2026-12-28T18:03Z The first start of the hosted jobs tested nothing (no Rust version was named). Started again, after one job on the pushed commit had passed all 108 tests.
- 2026-12-28T18:23Z Four steps on hosted machines: 1,660,172 orders, 0 wrong; 52 of 61 faults caught, the rest sorted. Review points are being repaired: one thing at a time under one device name, and the test of every order has the rule that was missing.
- 2026-12-28T18:27Z Review points repaired and committed on base/disks-refused, not pushed yet: 109 tests, clippy and the source checks are green. At the coordinator.
- 2026-12-28T18:28Z Pushed (244c03b18): a disk is said to be safe only when nothing of it is open or being opened. The test of every order and the faults run on hosted machines.
- 2026-12-28T18:46Z All orders of four steps on hosted machines: four of 1,744,132 were wrong, one case at a card that is changed during an opening. Repaired and committed, not pushed yet: 109 tests, clippy and the source checks are green.
- 2026-12-28T18:51Z Disks: a volume that is found stopped counts, whoever has opened it (d66007069, pushed). All orders of four steps and the 23 faults around the repairs run on hosted machines.
- 2026-12-28T18:59Z All orders of four steps on d66007069: 1,744,136, none wrong. Found while answering a question of the coordinator: ext4 says in another way that it has stopped; the service now reads that too (231b23d84, not pushed yet).
- 2026-12-28T19:05Z 23 faults put in around the repairs: 21 are caught, by the two others nobody loses anything. The branch is ready for its image run.
- 2026-12-28T19:06Z The rules for external disks were tried in 1,744,136 orders of four steps on d66007069: none ends wrong. Of 23 faults put in on purpose, the tests catch 21; by the two others nothing is lost. A volume with ext4 that has stopped after an error is seen now too (231b23d84); that is tried on a running system next.
- 2026-12-28T19:12Z Tried on a running system: a volume with ext4 stops after an error of its own, and the disk counts nothing. Before the repair the eject said done, and the picture saved just before was not on the disk. Now it says failed. A volume that nothing disturbs ends done, and its picture is there.
- 2026-12-28T19:21Z Image run 52367461543 on e09cbf16f: the branch with main as it is after the twenty-first joint branch. Tests, clippy and the checks of the sources pass on it.
- 2026-12-28T19:39Z Two people at one disk now stand on the new form of the records (local). The test of all orders has a second person: 71,188 orders of three steps, none ends wrong.
- 2026-12-28T19:41Z Two people at one disk: read and pushed (073473e124). All orders of four steps with a second person, and 120 faults put in on purpose, run on hosted machines, four jobs at a time.
- 2026-12-28T20:00Z Two people at one disk, all orders of four steps with the second person: 2,469,644 orders, 0 wrong. Of the faults put in on purpose, 60 of 120 are through. A test more: the first person comes back while the second goes on, also when the service has started again in between.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:32Z The 33 faults put in by hand about two people are sorted: 26 noticed, 7 not. For one of the seven a test is added: a second person's refused opening must not make the first one's eject end as failed. One more test: an opening waits until what a sign-out closes is closed. Both are red with the fault and green without. The other faults lose nothing for a person.
  - The small program for a second person's view is being written.
- 2026-12-28T20:55Z Saving to a full disk is being tried.
- 2026-12-28T21:12Z G29 was red in the image run 52367461543, by the test and not by the service: a stand-in disk that the runner made otherwise than described, and a row older than the service's own rule. The repair (d2b3ac2ca5) is read and pushed; run 52385946786 tries it.
- 2026-12-28T21:17Z The small program for a second person's view is being written; the service's side of it is written too. Handed over for the next session.
- 2026-12-28T22:13Z started
- 2026-12-28T22:16Z Taken up again. The repairs of the external disks' test, and the disks of a sleeping Windows, are merged into the work on a second person's view: 134 and 13 tests and clippy are green. Review points on the small program are being repaired.
- 2026-12-28T22:52Z The small program for a second person's view is being written; what there is waits for the coordinator's reading.
- 2026-12-29T00:02Z checked: The interface is agreed with Apps and Kit before it is built; read by both outside readers before it merges
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). The sign that a drive can be taken out is on main. Closing by itself is built and waits for the desktop's word.
- 2026-12-29T00:37Z Review points repaired.
- 2026-12-29T00:51Z The repairs of the small program for a second person's folder are read and accepted. A fresh outside reader has it now. Next it is brought together with main and tried on an image.
- 2026-12-29T00:51Z The branch is being brought up to date with main; tests again after it.
- 2026-12-29T01:35Z Waits for the memory of a virtual machine, which two others use at the moment.
- 2026-12-29T01:56Z Review points repaired, on the local branch. A trial in a virtual machine is still to come.
- 2026-12-29T02:04Z Taking over the last check: trying the small program with its latest, stricter system settings in a virtual machine before it goes in.
- 2026-12-29T02:20Z Tried the small program with its latest settings in a virtual machine: everything still works with them, all 45 checks and the harder cases. Also tried a volume spread over two disks: it is opened for nobody. The change is ready to be read before it is pushed.
- 2026-12-29T02:23Z The work is committed on its branch, not yet pushed. The virtual machine used for the trial is switched off.
- 2026-12-29T02:24Z Read, brought up to date with main and pushed. The first run on an image has begun (52432841978, with the test of external disks, G29), and the small program's tests as root beside it (52432841331).
- 2026-12-29T03:02Z Run 52432841978 on `base/disk-views` is green, and G29's evidence was read: on an image, the whole test passes, with two people who have one volume open. It joins the twenty-fourth joint branch (T2513).
- 2026-12-29T04:44Z assigned: os-coordinator
- 2026-12-29T04:44Z The branch is in the twenty-fourth joint branch, whose image run is going. The next step is the coordinator's: read that run.
- 2026-12-29T06:24Z The twenty-fourth image, which has this, is built for both processors. Its test of external disks is running (run 52449855772).
  - The desktop's side of it is on main since today: ejecting a disk that is in use says who uses it and can quit those apps. It comes into an image with the twenty-fifth.
- 2026-12-29T06:43Z The check of external disks passes on the twenty-fourth image, with two people at one disk (G29, run 52449855772). It lands with that image.
- 2026-12-29T08:23Z The full run of the twenty-fourth image passes in its disk checks. It lands with that image, after a short run of two repaired tests.
- 2026-12-29T10:03Z In the twenty-fourth image, on main. Left: other file systems as rows of the image's tests, what it costs in speed, and the dialog that names the app, which needs the desktop of the twenty-fifth.
- 2026-12-29T11:43Z An agent now writes the rows for the other file systems and measures what the rule costs in speed. The dialog that names the app is looked at by hand on image 25 or later.
- 2026-12-29T11:44Z started
- 2026-12-29T11:44Z Rows for a drive that comes to rest and is pulled out, on more file systems, and the measurement of its cost, are being written
- 2026-12-29T13:16Z Rows for FAT, exFAT, ext4 and NTFS pass in trials and fail without the rest; the speed figures are being measured on hosted machines
- 2026-12-29T14:02Z Measured on virtual sticks: resting costs a few seconds before a drive is safe; writing many small files to a FAT stick is far slower than to exFAT, with or without resting, which is being reported
- 2026-12-29T14:02Z Pulled out as soon as the desktop says it is safe, a stick with FAT, exFAT, ext4 or NTFS is clean and its file is whole, shown on an image. It takes 7 to 8 seconds, ext4 20 to 25.
  - Two thousand small files on a FAT stick took three and a half minutes. One mount option costs a tenth of a second for each file; it is being taken out, since the new rule does its work.
- 2026-12-29T14:55Z Without the slow option 2,000 small files are copied to a FAT stick in seconds and not in 208. But a file that was just saved while another program still used the stick can then be lost for up to a minute, as it can on exFAT today.
  - So both go in together: the change, and a repair that writes such a stick out every few seconds. The repair is being built.
- 2026-12-29T14:55Z Building the repair: a removable volume that was written to is written out every few seconds, so that the slow mount option can go
- 2026-12-29T15:25Z The repair is written: a FAT or exFAT stick open for writing is written out every 5 s. Unit tests and the program's tests as root pass, and fail without it; the image trials are running
- 2026-12-29T16:01Z Trials on an image: a FAT or exFAT stick that a program holds open keeps a file saved 10 s before it is pulled out (lost without the repair); idle, the stick is asked nothing; copy times are unchanged
  - One row of the disk test (ext4 coming to rest) took 42 s instead of about 20; ext4 is not written out by this change, and the same is seen with the writing out off. It is not settled why
  - The change goes to the outside reading next
- 2026-12-29T16:02Z What is written to a FAT or exFAT stick now reaches it every five seconds while something holds it open: a file saved ten seconds before the stick is pulled out is whole, where it was lost before. Copying is as fast as without it.
  - Ejecting an untouched stick takes some seconds longer until it says safe.
  - Two outside readings have begun, since a helper with the system's rights is changed. Then image 30.
- 2026-12-29T16:11Z Both outside readings are in and name the same weak spots: a stuck part of a disk must not hold up the healthy ones, the last look before a quiet close must come right before it, and a failed write must be remembered even if the service restarts at that moment. They are being repaired.
- 2026-12-29T16:11Z Review points of the writing out: both readings being judged and repaired on base/volume-sync, base/joint-29 merged in.
- 2026-12-29T16:58Z Review points of the writing out repaired and pushed (cb9a57c4ff): unit and root tests pass, each repair's test fails without it. Trials on an image are running.
- 2026-12-29T18:03Z Writing out: trials on an image and the whole external-disks test pass (base/volume-sync 12458ca44b). The ext4 delay came from the test answering only the first rest notice; with each answered, 13 to 20 s against 30. Ready for the coordinator's review.
- 2026-12-29T18:04Z Both outside readings are judged: of 19 points 14 were right and are repaired, 2 in part, 1 was not so, 2 stay with a reason. The repair is read by the coordinator and is in image 30's branch.
  - A round of writing is noted before it begins, so a loss is known even if the service starts anew in the middle of it.
  - A partition that hangs no longer keeps the others of the disk from closing; the eject says after a minute that it did not work.
  - Left: the full run of image 30, and a real stick.
- 2026-12-29T19:44Z Coordinator: the sign that a drive may be pulled out is in image 30's branch, which is ready and waits for image 29. A real stick is tried on the test PC when image 30 is there.
- 2026-12-29T21:24Z blocked: Built, read and in image 30's branch, which goes out after image 29. Then a real stick is pulled out on the test PC, and the cost in speed is measured there.
- 2026-12-30T02:57Z Image 30: the slow ext4 row is the test waiting on a second notice that never comes; repaired on a branch, proof runs going
- 2026-12-30T03:44Z A freshly formatted stick is sometimes shown as not readable until it is plugged in again: 3 of 6 whole test runs, never in 144 short ones. Not known yet whether the test or our disk service is at fault. Four runs that write down everything at that moment are started.
- 2026-12-30T04:22Z On main with image 30: a few seconds after the last write a drive can be pulled out, and the service says so. Left: the stick that sometimes is not seen after formatting, the cost in speed, and a real stick.
- 2026-12-30T05:32Z The stick that sometimes was not seen: the test's fault, not the system's. It formatted a stick before the system had finished noticing it, and nothing looked again.
  - Repaired in the test: 0 of 60 blank sticks failed with it, 15 of 240 without. A stick formatted elsewhere is read normally.
  - Left: a real stick at the test PC, and the cost in speed.
- 2026-12-30T07:04Z On the test PC with image 30. Left: a real stick, and what it costs in speed.
- 2026-12-31T04:34Z checked: A drive that nothing is writing to is brought to a state on its own, within seconds, in which pulling it out loses nothing and leaves its file system clean; shown for FAT, exFAT, NTFS and a Linux file system by pulling a virtual stick at that moment
- 2026-12-31T04:34Z blocked: Left: a real stick pulled out at the test PC, the cost for one large file, and the dialog that names the app.
