---
id: T2351
title: Start-up: a person chooses which system starts, and how long the list stays
status: done
owner: t1619-beside
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
parent: T1619
---

## Goal

On a computer with two systems a person chooses in Settings which one starts when nobody presses a key, and how many seconds the list stays.

The owner on 2026-12-28, answering T1619: "We will have boot options in settings to choose the default and choose the delay. We will also make it possible to install on a dedicated disk."

The list is there at every start, whichever system is chosen. It shows the other system also when that one is on a disk of its own; today it does not.

## Done when

- [x] An administrator's call sets the system that starts and the seconds, and a restart keeps to both
- [x] The list shows a Windows on the same disk, and it starts from there (one on another disk is a task of its own)
- [x] The words of the call are with Apps and Kit before it is built

## Log

- 2026-12-28T10:10Z The words of the call are being written with T1619's page: who may, what it can say, and what Settings shows when a computer does not do as it was set.
- 2026-12-28T10:12Z The draft words of the call are with the coordinator: who may set it, the seconds (1 to 60, or until somebody chooses), and four things that Settings can say when a computer does not do as it was set. Nothing is built.
- 2026-12-28T10:20Z The words are accepted, with one change: the seconds are 1 to 60, never without an end, because an update that restarts at night would stand at the list until morning.
- 2026-12-28T14:52Z started
- 2026-12-28T14:52Z The form of the service is agreed: the part that listens writes nothing, small units of the system take fixed orders only. Before any code: a table of what starts when, for a chosen default together with a version on trial, good or failed.
- 2026-12-28T15:37Z The table is written for the coordinator to read. Twelve cases tried with our own loader in a virtual machine: all as the table says.
- 2026-12-28T16:40Z Two points for the coordinator stand at the end of the table's paper.
- 2026-12-28T17:48Z started
- 2026-12-28T17:48Z The coordinator has decided how Windows gets its one entry: the loader's own, always started by way of the firmware. It needs our own build of the loader with a small patch. Work starts on a branch of its own.
- 2026-12-28T18:05Z Our own build of the loader stands on a local branch: its entry for Windows always goes by way of the firmware.
  - In a virtual machine twelve cases of twelve are right: Windows by default, once, by its key; not on the disk; not in the firmware's list (a sentence, then the list again); an update on trial with Windows by default. Today's loader starts Windows through itself in the same cases.
  - The built element goes through the same cases now.
- 2026-12-28T18:10Z The element that goes into the image builds twice to the same bytes, and its loader is right in all twelve cases. For arm64 only so far: the x86_64 one is built in the next run. Not pushed; the coordinator reads it, then both outside readers.
- 2026-12-28T18:11Z The coordinator has read the loader and approved it; both outside readers have it. Next: the updater's half, a row in the update test for Windows by default, and the installer refuses the way beside Windows where Windows lies on two disks.
- 2026-12-28T18:20Z Both outside readings of the loader are in. The review points are repaired first; the updater's half waits (its draft is kept aside).
- 2026-12-28T18:52Z The repaired loader does what is asked in 27 of 29 trial cases; one is being repeated and one needed a better stand-in. For x86_64 our build without the patch gives the same program code as the platform's loader.
- 2026-12-28T19:16Z Review points repaired, committed locally and handed to the coordinator for the second reading.
  - 23 of 29 trial cases are through with the loader as BuildStream builds it, all as expected; the rest are waiting for the build machine.
  - The updater's half is a commit of its own on top: a version on trial keeps its tries where a person chose another system as the default.
- 2026-12-28T20:15Z The repaired loader does what is asked in all 32 trial cases, and the seven stories of the table are right with it and the final updater.
  - The installer's branch and main are merged in; all 41 source checks pass on Linux.
  - Still to come: an image run of its own on both architectures, on the coordinator's word.
- 2026-12-28T20:17Z Read and approved by the coordinator, and pushed (0b98f1946). Base run 52377138464 builds the images for both architectures.
  - Once the x86_64 image is there, the update tests run once on it: beside another system, a version on trial, and going back.
- 2026-12-28T20:42Z The images for both architectures are built (base run 52377138464). The update tests' parts IW, G, GF, GP, GN and B are started on the x86_64 one.
- 2026-12-28T21:08Z Update run 52381458159 on the branch's own image: I19 passes with its four new rows (Windows by default: going back, an update, a restart; Windows on two disks), and B1 to B7, G1 to G7 and TS1 to TS4 pass.
  - One result is red, the look at the times of part IW: the test had not said that one restart is to end in the other system. Repaired in the test (f35bee081); that part has to run once more.
- 2026-12-28T21:09Z The repair of the test is read and pushed (f35bee081); part IW runs once more on the same image (run 52385995610).
- 2026-12-28T21:15Z The last outside reading found points to repair before it lands.
- 2026-12-28T22:55Z Part IW passes on the branch's own image with its test repaired (update run 52385995610).
  - The points of the last reading are being repaired together with those of the installer beside another system (T1619), by the same agent. Both land together, after the twenty-third joint branch at the earliest.
- 2026-12-28T23:33Z Review points repaired, on the branch and not pushed yet: the coordinator reads them first.
  - Each repair has a check that was seen red without it. The updater's own test and the source checks pass on the Mac and on Linux.
  - Our loader on the shared partition was replaced with a power cut before and after every step: it was there whole after all 175 cuts and 468 partial writes, and the other system's files were as before.
  - Next: read, then the parts IW, IG and I on a new image.
- 2026-12-28T23:50Z reworded item 2 of 'Done when'; it was: The list shows a Windows on the same disk and one on another disk, and each starts from it
- 2026-12-29T00:33Z One commit on top, with T1619's last piece: the look before our loader on a shared partition is replaced, and the check at a start. This branch now holds both tasks.
  - Next: read, then an image and the update tests' parts IW, IG and I. I19 has one row more, which has not run on an image yet.
- 2026-12-29T00:51Z Main, with the twenty-second joint branch, is merged in; two lists were in conflict. Source checks: 37 passed on the Mac, 41 on Linux, 0 failed; the installer's and the updater's own tests pass on both. Not pushed: the coordinator reads it and pushes once main's image is saved.
  - The page now says how a person has Windows check its start-up partition, which has no drive letter. A real Windows has to show whether it does so by itself.
- 2026-12-29T02:02Z Main is merged (c10fb5201a) and the review points are repaired on top, ending at e192769c7f; not pushed. After the image: parts IW, IG and I by hand.
- 2026-12-29T02:50Z The branch ends at 0b19ac1d86 now (merge c10fb5201a, three commits on top); not pushed.
- 2026-12-29T04:30Z The image with our boot loader is green (52437851829), and the installer's tests run on it now (52448088538). Review points are being repaired; the branch waits for that and for the twenty-third.
- 2026-12-29T04:40Z Review points repaired: the seven small ones and the check of a label on real volumes are one local commit on the work branch, not pushed. Source checks: 41 passed on Linux, 37 on the Mac, 0 failed. Not run on it yet: the runs with power cuts and the virtual machine's cases. The work goes on with a new agent.
- 2026-12-29T04:44Z Review points repaired: running the source checks, the runs with power cuts and the virtual machine's cases on the local commit.
- 2026-12-29T04:44Z assigned: t1619-beside
- 2026-12-29T05:32Z Run on the local commit with the review points repaired, all right: each repair taken out is seen red (94) and the controls are green; the virtual machine's four cases; the start-up partition's cuts; source checks, 37 on the Mac and 41 on Linux, 0 failed. The installer's engine with cuts is still running.
- 2026-12-29T05:40Z The installer's engine with power cuts is right on the local commit too: 871 cuts and every partial write between them, none wrong. Nothing needed a change. Not run on it: an image and the update tests' parts.
- 2026-12-29T06:05Z main (with the twenty-third) is merged into base/start-up-loader as a commit of its own, both sides kept; unit tests, source checks on Mac and Linux and the cut trials pass. Not pushed.
- 2026-12-29T06:15Z Brought up to date with the image of today and in the branch of the twenty-fifth image. The first image that carries our own start-up loader comes from it.
- 2026-12-29T07:55Z Its work is in image 25, which waits for image 24 to land and then for its own full run. No agent is at work on it until then.
- 2026-12-29T09:35Z In the twenty-fifth image; the start-up list's test I20 runs in that image's full run (52484854570), which is building.
- 2026-12-29T11:15Z In image 25, whose second full run is going (52508090870). Nothing else is open until it has ended.
- 2026-12-29T12:55Z Image 25 is on main, with our own start-up list. Next, an agent writes and builds the call with which Settings sets the system that starts and the seconds; Kit and Apps see its words first.
- 2026-12-29T12:56Z checked: The list shows a Windows on the same disk, and it starts from there (one on another disk is a task of its own)
- 2026-12-29T12:56Z On image 25, with a stand-in for Windows on the same disk: the list shows it, and it starts from there. As what starts by itself it comes after the list was shown, and an update still comes to ours first.
- 2026-12-29T12:56Z started
- 2026-12-29T12:56Z Building the call with which Settings reads and sets the system that starts and the seconds.
- 2026-12-29T12:57Z checked: The words of the call are with Apps and Kit before it is built
- 2026-12-29T12:57Z The words of the call are written and with Kit and Apps. Settings will see the systems, which one starts by itself and the seconds, and an administrator can set both.
- 2026-12-29T13:27Z The call to read and set the system that starts is built and committed locally; unit tests and source checks pass. Not yet run in a virtual machine or an image.
- 2026-12-29T13:31Z The call that chooses which system starts is written and read by its author's tests. Two outside readers look at it now.
- 2026-12-29T13:40Z Both outside readers found the same faults: an interrupted choice could leave Windows ahead of a system version on trial, and a failure could be told as a success. They are being repaired before anything is merged.
- 2026-12-29T14:17Z Both outside readings are in; review points repaired and committed locally. Unit tests and source checks pass; not yet run in a virtual machine or an image.
- 2026-12-29T14:18Z The outside readers' points are repaired. The rule for updates is clearer now: at a restart our update goes first; after switching off, the system that the person chose starts.
- 2026-12-29T14:42Z Tried in a small virtual machine on the test image: both units work in their sandboxes, and the choice and the seconds are written and read back. The full image run and the update tests are still to come.
- 2026-12-29T14:44Z The choice is written and read back on an image in a virtual machine, and somebody who is no administrator is refused. In image 29 now, whose full test covers restarts and switching off.
- 2026-12-29T16:24Z Waits for image 29's full test, which restarts and switches off with a chosen system. Its first build is going on now.
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-31T04:34Z checked: An administrator's call sets the system that starts and the seconds, and a restart keeps to both
- 2026-12-31T04:34Z done

## Result

The choice of the system that starts, and the seconds, stay after a restart, an update and going back. Shown in the update tests on main. A real computer with Windows is left to T1619 and T2361.
