---
id: T1619
title: Installer: beside the system a person already has
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T04:34Z
blocked: Needs a person beside a computer with a real Windows, and the Mac's half.
parent: T1558
---

## Goal

A person installs the system beside the one they have, and keeps both.

The owner in T1558, 2026-12-26, about the first version erasing the whole disk: "Ok, but I think we'll quickly need to support partitioning. Especially on mac where people will pretty much need to install side by side."

On a PC it means: make room beside Windows without losing anything, even when its disk is encrypted; a place for our boot files beside Windows' own; and start-up keys that let both systems start.

On a Mac the place is made from macOS, and the engine takes the partitions it is given. That part is the Mac area's.

It follows the first installer (T1559, T1561), and what is built there must not stand in its way.

## Choice

How should our installer put Rouge beside Windows, on a PC that keeps both?

You said that we will quickly need this. The design is written and nothing is built. In every case Windows stays as it is, and a short menu at the start of the computer lets people choose. Three things are yours to decide.

One thing to know first: new PCs encrypt Windows. When something about the start of the computer changes, Windows may ask for a recovery key of 48 digits. Many people do not know that they have one. So our page first helps them find that key and pause the encryption, in Windows, before anything is changed.

a) Who makes room on the disk?
- Recommended: Windows does, with its own disk tool. Our page shows each step. Later, our app that makes the USB stick can do the steps for them. Example: Ana frees 100 GB in Windows, restarts with our stick, and it finds the free room.
- Or our installer does it all. That is one step less for Ana. But it cannot do it on an encrypted disk, and in our trial it did not notice that Windows was only asleep, which can damage that Windows.

b) Which one starts when nobody presses a key?
- Recommended: Rouge, after a list of five seconds with Windows in it. Ana can turn that round in Settings.
- Or Windows. Nothing changes for others in the house, but many people would not find Rouge again.

c) How much free room do we ask for at least?
- Recommended: 40 GB, and we suggest 100. A laptop with 60 GB free can take part. With 40 GB, about 19 are left for Ana's own files, and the screen says so before anything starts.
- Or 64 GB, as when Rouge has the whole disk. That is more comfortable, but this laptop is refused.

None of this has been tried with a real Windows yet. Before anybody gets it, we need one session with a person beside a PC that has a fresh Windows and nothing to lose on it.

1. All three as recommended: Windows makes the room, Rouge starts after a five-second list, 40 GB at least
2. I answer point by point
3. Not now: first finish the installer that takes the whole disk

Lean: 1

## Answer

- 2026-12-28T09:57Z option 1: All three as recommended: Windows makes the room, Rouge starts after a five-second list, 40 GB at least; We will have boot options in settings to choose the default and choose the delay. We will also make it possible to install on a dedicated disk. 40GB can be the min, but let's show warnings under 100GB.

## Done when

- [x] A design on one page: how room is made beside Windows, encrypted or not, what can go wrong at each step, and what is checked before anything is written
- [x] The engine installs into partitions it is given, on a disk that holds another system, and a test shows that nothing of the other system changed
- [ ] Both systems start after it, with protection at start-up on
- [ ] The Mac's installation uses the same engine

## Log

- 2026-12-26T11:48Z The Mac area has read the first installer's engine: nothing in it stands in the way. For installing into given partitions it will need:
  - disks with 4096-byte sectors, which it refuses today;
  - partitions taken by what they are and not by their number, with checks on those partitions only and the rest of the disk left as it is;
  - more than one start-up partition on the disk, and one that already holds files that must stay;
  - a computer whose own secret comes from another part than a security chip of a PC;
  - a swap partition that is already there.
- 2026-12-27T05:21Z From T1876: a boot image that another system put directly into EFI/Linux stays there beside ours and would show in our start menu. To be decided with this task: hide it, or show it with that system's name.
- 2026-12-27T06:44Z From T1876: after an installation into given partitions, the start-up partition's fallback loader is ours. A computer that loses its firmware's list of what to start may then start our system instead of the other one, so the page for people should say how to pick the other system again.
- 2026-12-27T19:30Z assigned: t1876-into
- 2026-12-27T19:30Z The page starts now: the engine that writes into given partitions is on main (T1876), so what is missing is how the room is made and what a person has to do first. The page comes to the coordinator, then its choices to the owner. Nothing is built before.
- 2026-12-27T19:31Z started
- 2026-12-27T19:37Z The sources for the page are read: Microsoft's documents on encryption, shrinking and start-up partitions, the UEFI and chip specifications, the boot loader's and the updater's source.
  - One finding changes the plan: Windows does not support two start-up partitions on one disk, and the updater already knows a separate partition for the boot images beside a small shared one.
  - Next: small trials with made-up disks.
- 2026-12-27T19:55Z The design page is written and with the coordinator. Nothing is built.
  - It recommends that Windows makes the room itself, that its start-up partition is shared and gets only our small loader, and that our boot images go on a boot partition of our own.
  - Tried with made-up disks and a stand-in for Windows' start program: our loader on a start-up partition of 100 MB starts an image from the boot partition, and its menu starts the other system directly.
  - Also tried: the usual tool for shrinking a Windows partition from outside does not notice a hibernated system. That is why the page rules it out.
  - Not verified: anything on a real PC with Windows.
- 2026-12-27T20:07Z asked: How should installing beside Windows work? The design is written, nothing is built. Three points are yours. How it works, in short. The person makes free room on the disk, our installer puts the system into that room, and afterwards a small menu at the start lets them choose. Windows stays as it was. The delicate part is that new PCs encrypt Windows by default and tie the key to how the computer starts. We change that, so Windows could ask for a 48-digit recovery key. That is why the page has the person look up that key and pause the encryption, in Windows, before anything else. a) Who makes the room? - Windows does it, with its own disk tool, led by a page of ours. Later our app that makes the USB stick presses those buttons for them. Example: Ana opens Windows' disk tool, takes 100 GB from C:, restarts with our stick, and it finds the free room. - Or our installer does all of it. One step less for Ana, but it cannot work on an encrypted disk. On the others we saw it shrink a disk without a warning although Windows was only asleep, which can damage that Windows. My recommendation: Windows does it. b) What starts when nobody presses a key? - Ours, after a list of five seconds with Windows in it. Ana can turn it round in Settings. - Or Windows, until she changes it. Nothing changes for others in the house, but many people would not find our system again. My recommendation: ours, after the list. Choosing Windows restarts the computer straight into it, so that its encryption notices nothing of us. c) How much room do we ask for at least? - 40 GB, with 100 suggested. A laptop with a 256 GB disk and 60 GB free can take part. About 19 GB are left for Ana's own files, and the screen says so before anything starts. - Or 64 GB, as for a whole disk. More comfortable, but that laptop is refused. My recommendation: 40 GB. What you should know: none of it was tried on a real Windows. Before anyone gets it we need one session on a PC with a fresh Windows and nothing to lose on it, with a person beside it. (1: All three as recommended: Windows makes the room, ours starts after a five-second list, 40 GB at least; 2: Point by point, in my answer; 3: Not now: first finish the installer for a whole disk)
- 2026-12-27T20:07Z checked: A design on one page: how room is made beside Windows, encrypted or not, what can go wrong at each step, and what is checked before anything is written
- 2026-12-27T20:15Z Read and tried for the page: our system never needs the chip's lockout password. On a made-up chip with an unknown one, our key stays the same, even while the chip is locked out.
- 2026-12-28T09:32Z reworded: How should our installer put Rouge beside Windows, on a PC that keeps both? You said that we will quickly need this. The design is written and nothing is built. In every case Windows stays as it is, and a short menu at the start of the computer lets people choose. Three things are yours to decide. One thing to know first: new PCs encrypt Windows. When something about the start of the computer changes, Windows may ask for a recovery key of 48 digits. Many people do not know that they have one. So our page first helps them find that key and pause the encryption, in Windows, before anything is changed. a) Who makes room on the disk? - Recommended: Windows does, with its own disk tool. Our page shows each step. Later, our app that makes the USB stick can do the steps for them. Example: Ana frees 100 GB in Windows, restarts with our stick, and it finds the free room. - Or our installer does it all. That is one step less for Ana. But it cannot do it on an encrypted disk, and in our trial it did not notice that Windows was only asleep, which can damage that Windows. b) Which one starts when nobody presses a key? - Recommended: Rouge, after a list of five seconds with Windows in it. Ana can turn that round in Settings. - Or Windows. Nothing changes for others in the house, but many people would not find Rouge again. c) How much free room do we ask for at least? - Recommended: 40 GB, and we suggest 100. A laptop with 60 GB free can take part. With 40 GB, about 19 are left for Ana's own files, and the screen says so before anything starts. - Or 64 GB, as when Rouge has the whole disk. That is more comfortable, but this laptop is refused. None of this has been tried with a real Windows yet. Before anybody gets it, we need one session with a person beside a PC that has a fresh Windows and nothing to lose on it. (1: All three as recommended: Windows makes the room, Rouge starts after a five-second list, 40 GB at least; 2: I answer point by point; 3: Not now: first finish the installer that takes the whole disk)
- 2026-12-28T09:50Z priority: high
- 2026-12-28T09:57Z answered: option 1 (All three as recommended: Windows makes the room, Rouge starts after a five-second list, 40 GB at least); We will have boot options in settings to choose the default and choose the delay. We will also make it possible to install on a dedicated disk. 40GB can be the min, but let's show warnings under 100GB.
- 2026-12-28T10:04Z priority: cleared
- 2026-12-28T10:04Z Answered by the owner, and recorded as D463. It is built now, in this order:
  - The engine's part: a boot partition of our own, partitions made in the freed room, Windows' files left alone, both sets of start-up keys, and every check before the first write.
  - The way back and the removal, in the same stage.
  - The list at the start with Windows in it, five seconds, ours first. The choice in Settings is T2351.
  - A disk of its own beside one with Windows works already with the whole-disk installer; new is that the list shows that Windows too.
  - The least room is 40 GB. Under 100 GB the installer warns, also for a whole disk.
- 2026-12-28T10:10Z Stage 1 starts with a page for the coordinator: the pieces in the order they would land, each with its tests, and the new words that the installer's screens need. No code before it is read.
- 2026-12-28T10:12Z The page with the pieces of stage 1 and the draft words for the installer's screens are with the coordinator. No code yet.
  - Two findings:
  - The installer writes no start entry today. Beside Windows it must, also on a disk of its own, or the list may never be seen.
  - The part of the installer that writes start-up keys is not built. Without it, a computer with both systems works with Secure Boot off only.
- 2026-12-28T10:20Z The page is accepted. Pieces 1 and 2 are being built now, as one first push:
  - The image and the updater learn a separate partition for our boot images.
  - The installer's command learns to install beside a start-up partition that belongs to another system.
  - The warning under 100 GB comes with them, as a change of its own. The part that writes keys is a task of its own, T2361.
- 2026-12-28T11:07Z Pieces 0, 1 and 2 are written; not pushed yet.
  - The other system's start-up partition is mounted read-only on the installed computer: measured on a test image, not one bit of it changes then, while an ordinary mount marks and changes it.
  - The warning under 100 GB is in the installer's service, its stand-in and the command.
  - Test I19 (beside a stand-in for Windows) is written and gets a job of its own in the updates tests; it has not run yet.
  - The unit tests and all 34 source checks pass. Trials on disk images are waiting for the shared build machine.
- 2026-12-28T11:34Z The installer's engine was tried on a disk image with the real tools (only bootc's own part was played), beside made-up files of another system.
  - A power cut before every command, 180 in all: each time the other system's files are whole or put back by the first step of the next run, and nothing outside our partitions changes.
  - In the seconds around the loader's installation the file that the firmware falls back to is ours; the other system still starts from the firmware's list then.
  - Three commits are ready for reading; not pushed.
- 2026-12-28T11:38Z The first pieces are written and read by the coordinator: the image and the updater know a start partition of our own beside the shared one, and the installer's engine can use it (for tests only).
  - Before an image run three things are repaired: how rarely Windows' partition is opened for writing, a damaged partition that has to stay shut, and the room for swap in the warning about small disks.
- 2026-12-28T11:56Z Review points repaired, and the first push is made to base/beside-windows (03512b7d3): the x86_64 image is being built.
  - When it is there, the parts IW, IG and I of the updates tests are started on it by hand.
  - The other system's start-up partition is now opened for writing only where the boot loader's own tool would write; compared with that tool in 15 states on a test image.
- 2026-12-28T11:59Z The three repairs are read and good. The shared start-up partition is now opened only where a newer boot loader of ours is really written. Both outside readers have the installer's engine; its first test with a stand-in for Windows starts when the image is built.
- 2026-12-28T12:10Z Two outside readers have read the installer's engine. Both came to the same point, and the design gets simpler for it.
  - Until now the boot loader's own installer replaced Windows' fallback start file, and ours put it back afterwards. A power cut at a bad moment could have lost that file.
  - From now on no program of ours writes to a file of Windows' at all, neither at the installation nor at an update. Only our own loader and its settings are added.
  - Most of the recovery code goes away with it. The changed part is read once more by both.
- 2026-12-28T12:10Z The image's build stopped at its last step: the base already brings an empty /efi.
  - It is now cleared and made again beside /boot; every image so far had it, empty.
  - The build runs again; the three tests on it follow.
- 2026-12-28T12:21Z A simpler rule for the other system's start-up partition, after the review: one file of ours goes there and nothing else is ever written.
  - So nothing has to be copied or put back any more. The code is being made smaller for it.
- 2026-12-28T12:31Z The image with the installer's part beside another system is built. Its three installer tests are started on it by hand (IW beside a stand-in for Windows, IG, I).
- 2026-12-28T12:47Z The test beside a stand-in for Windows passes on the built image in its first form (14.5 min); the two other installer tests are still running. Review points repaired in a local commit, not pushed: its trial on loop disks and the new form of the test have not run yet.
- 2026-12-28T12:57Z Taken up again. Order: read the run's finished parts, try the new form of the engine on a loop disk (whole, then with a power cut at each step), then the diff to the coordinator.
- 2026-12-28T13:01Z Run 52295461744 has ended green in all three parts, on the built x86_64 image with the installer's engine in its first form. No row failed.
  - IG: I15 (into given partitions beside another system, 4096-byte sectors), I16 (the second system of a stick), I17 (a damaged stick, and a person who is quick), I18 (damage in the second system alone).
  - I: I1 (what must be refused, then installs from the registry and offline), I2 (from the registry, Secure Boot on, an update and back), I3 (offline, Secure Boot off).
  - IW: I19 (beside another system, whose start-up partition stays its own).
  - In each part no start, restart or shut-down was slow or hung.
  - It says nothing about the simpler form of the engine, which has not run on an image yet.
- 2026-12-28T13:03Z The first form's run (52295461744) read for the two parts that have ended; IG is still going.
  - IW, 14.5 min in all: I19 and the check for slow starts pass. The evidence was read, not only the result: after the cut, the installation, an older loader, an update, a version that fails and going back, every file of the stand-in for Windows is as before.
  - I, 15.8 min in all: I1, I2, I3 and the check for slow starts pass, so an installation on a whole disk is as it was.
  - Both speak for the engine's first form. The new one has not run there.
- 2026-12-28T13:07Z Run 52295461744 has ended green in all three parts (first form of the engine).
  - IG, 28.6 min in all: I15, I16, I17, I18 and the check for slow starts pass. In I15 every byte outside the given partitions, and the start-up partition's other files, are as before after the cuts, the installation, an update and going back.
  - With IW and I, read before, the first form has no open failure. The new form waits for its trial on a loop disk.
- 2026-12-28T13:09Z assigned: t1619-beside
- 2026-12-28T13:50Z The trial on a loop disk stands in the build machine's line for 50 min now; nothing of it has run yet. Meanwhile:
  - A file that a repair leaves behind after a second power cut is now taken away by the next run. Its unit checks fail with the repair taken out.
  - The trial has become harder: beside a cut before each step, it also tries a disk that kept only some of the last writes.
  - The local work is being split into commits. Source checks: 34 passed, 3 need Linux.
- 2026-12-28T14:04Z The question that decided over every installation is answered: a disk that the real bootc 1.17.6 made from our sealed image has the boot loader and the boot image in its store under the digest that the engine computes, byte for byte the same. One changed bit is refused.
  - The trial's own script had two faults (none in the engine) and is in the line again.
- 2026-12-28T14:41Z The engine's new form has run on a loop disk with the real tools (only bootc's own part is played), beside made-up files of another system.
  - Whole: only our boot loader has come there; every other file, and every byte outside the given partitions, is as before.
  - With the power cut before each step, also in the recovery after a cut, 244 in all: each time the other system's files are whole, and the next run takes away what was ours.
  - The leftover file is seen with the engine as it was (2 of 18 cuts) and is gone with the repair.
  - A folder of ours that still holds old content pointing at the other system's files: refused in all 11 states, not one bit changed.
  - One last part is run again, because the checker's own rule was too strict there.
- 2026-12-28T14:51Z The last part is right too. Beside the 244 cuts, 252 states of a disk that kept only part of the last writes were tried: the other system's files are whole in every one.
  - In 224 the next run clears what was ours. In 28, all from a second cut during the clearing up, it refuses and changes nothing; a person then needs the other system's own disk check. That goes into the installer's words later.
  - The work is in four local commits, not pushed. Source checks: 34 passed, 3 need Linux. The coordinator reads the diff next.
- 2026-12-28T14:52Z The coordinator has read the four commits and approves them for a push after the outside readings, so that the image is built once. Nothing is changed or pushed until then.
- 2026-12-28T15:00Z The first outside reading is judged by the coordinator; review points are being repaired. The trials on a loop disk are run again afterwards. Nothing is pushed.
- 2026-12-28T15:37Z Review points repaired in two local commits: our boot loader has a folder of its own on the shared start-up partition. Unit tests 0 failed (Mac and Linux), check-sources 34 passed. The trials with cuts wait for the shared lock.
- 2026-12-28T16:10Z Ready to read: 6b48a2cc0..e287189f8, two local commits. First run of the trials: theirs whole in every state, no partial write refused in a recovery any more. A second run on the final code waits for the shared lock.
- 2026-12-28T16:40Z Trials on the final code: 716 cuts of 716 right; 192 partial writes and 11 states of old content, the other system's files whole in all, 22 of them refused with not a bit changed. Unit tests 0 failed. Waits for the coordinator's reading, then one push.
- 2026-12-28T16:45Z The coordinator has read the range. Two points go on top as one commit, then main is merged and pushed.
- 2026-12-28T17:13Z Our loader's file on a shared start-up partition is now replaced in an order that a power cut cannot break: the whole file system, then the folder, and the file before it freed only after that. Tried on a loop disk: 95 cuts and 536 partial writes, one of the two whole at each.
  - A wrong number of free clusters no longer refuses the installation; every cut of the installation is being run again from such a partition.
  - Kept for the merge: the step that marks a start good (T2433) must ask for the boot partition here, and I19 must look there.
- 2026-12-28T17:30Z The two points are one commit, be8103e9f. Then T2433's repair and main are merged in, and one commit on top, 7555230fd: the step that marks a start good asks for the boot partition, and I19 looks there in both rows.
  - Self-tests and unit tests: 0 failed. Source checks: 36 passed, 0 failed, 3 need Linux.
  - Not pushed: the coordinator reads both commits first.
- 2026-12-28T17:41Z Every cut of the installation again, now from a start-up partition with a wrong number of free clusters: 716 of 716 right, the other system's files whole in each.
- 2026-12-28T17:42Z The trial with the key d is done and right; its line is in T2436.
  - The words on start-up protection are set against the service's new fields. No page of the installer exists yet to put them on, so nothing of the screens goes with the twenty-second.
- 2026-12-28T19:20Z Main is merged in and the branch is pushed (d978218bd); base run 52367299408 builds the image.
  - Once the image is uploaded, the parts IW, IG and I of the update tests are started by hand on that run.
- 2026-12-28T20:18Z The image of base run 52367299408 is built; the update tests' parts IW, IG and I are started on it.
- 2026-12-28T20:42Z On an image (I19, run 52377389149): the other system's files are as before in every state, also after a power cut in the middle, an update, a version that fails and going back. Only our own folder is added on its start-up partition.
- 2026-12-28T20:49Z Update run 52377389149 is green on the branch's own image (d978218bd): I1 to I3, I15 to I19 and the three looks at the times.
  - The new I19 has run for the first time: installing beside another system, a power cut on the way, updates, going back and a withdrawn key leave the other system's files as they were.
- 2026-12-28T21:15Z The last outside reading found points to repair before it lands.
- 2026-12-28T21:23Z An installation typed by hand beside another system, possible only on a development image, can remove that system's start entries after an unfinished try. Repaired before this is offered to anybody.
- 2026-12-28T22:14Z The points of the last reading are being repaired, on both branches, each with a trial.
- 2026-12-28T23:23Z Review points repaired, on the branch and not pushed yet: the coordinator reads them first.
  - Each repair has a check that was seen red without it. The unit tests and the source checks pass on the Mac and on Linux.
  - With made-up disks and a power cut before every step: 115 of 115 cuts of a first installation right, 384 of 384 of the runs after it. The other system's files were as before each time.
  - Next: read, then the parts IW, IG and I on a new image.
- 2026-12-28T23:50Z The repaired installer and the repaired loader are read and approved by the coordinator. One piece comes first: our start no longer checks and repairs the start-up partition that belongs to the other system.
  - Then a run on an image, and both outside readers once more.
- 2026-12-29T00:33Z The check at our start now passes over the start-up partition that stays the other system's. Seen with the real systemd in a virtual computer, with the mark of a partition that was not unmounted on both: ours is mended, the other is byte for byte as it was.
  - A computer with one start-up partition has it checked as before.
  - Our loader there is replaced only where a look that writes nothing finds no damage; else it is said and the loader stays. 175 cuts and 465 partial writes again: ours whole each time, and 257 next runs right.
  - The installer's question now says that whatever was put since into a root that only our record names is lost too.
  - Source checks: 37 passed on the Mac, 41 on Linux. One commit, not pushed: the coordinator reads it first.
- 2026-12-29T00:34Z The start-up partition that stays another system's is no longer checked or repaired by our start, and our loader there is replaced only where nothing is damaged. Read by the coordinator; both outside readers have the whole of it now. Next: an image and its three update groups.
- 2026-12-29T00:48Z One of the two outside readings is back. Its points are being judged and repaired before the image is built; the second reading is still under way.
- 2026-12-29T00:52Z Both outside readings are back. They agree on several weak places, most of them about a disk that was changed by somebody between two attempts to install.
  - The answer is less code that decides by itself: one strict rule for a damaged start-up partition, a question where the installer used to assume, and a refusal that names the file where it is not clear whose it is.
  - It is offered to nobody before it was tried beside a real Windows.
- 2026-12-29T01:26Z Review points repaired in the working tree, each seen red once with its repair taken out; the trials with the real tools run next.
- 2026-12-29T02:02Z Review points repaired: three commits on the merge of main, ending at e192769c7f, not pushed; for the coordinator to read.
  - Each repair was taken out once and its test seen red. The source checks pass on the Mac (37) and on Linux (41), 0 failed.
  - The start check, the seed and the loader's update were tried on a real systemd in a small VM, with one and with two start-up partitions.
  - Not run yet: I15 and I19 with their new texts, which need an image.
- 2026-12-29T02:50Z Review points repaired, final: the three commits end at 0b19ac1d86 (they were joined again after a clearer refusal text; e192769c7f is no more). Not pushed; for the coordinator to read.
  - The installer on a loop disk, cut at every write and with torn writes: 871 of 871 right, the other system's files whole in each.
  - The loader's update, cut in the same way in eleven stories: right in each.
  - Source checks on the final commit: 37 passed on the Mac, 41 on Linux, 0 failed.
- 2026-12-29T03:06Z Read by the coordinator: the merge of main and the repairs of the fourth outside reading, up to 0b19ac1d86, with no fault found. Pushed; its image run is 52437851829, after which parts IW, IG and I are started on it.
  - One outside reader has the changed functions alone, as the last reading. It is still for tests only: nobody is offered it before it was seen beside a real Windows.
- 2026-12-29T03:14Z The range is read and pushed. Seven small points of a last outside reading of the changed functions are being repaired, locally.
- 2026-12-29T04:22Z Image run 52437851829 of base/start-up-loader is green (image, products, lint). The installer's test groups run on that image now: 52448088538 (IW, IG, I).
- 2026-12-29T04:40Z Review points repaired: the seven small ones and the check of a label on real volumes are one local commit on the work branch, not pushed. Source checks: 41 passed on Linux, 37 on the Mac, 0 failed. Not run on it yet: the runs with power cuts and the virtual machine's cases. The work goes on with a new agent.
- 2026-12-29T04:51Z The installer's tests IW, IG and I passed on this branch's image (run 52448088538). The repairs made since then are being tried on their own.
- 2026-12-29T05:40Z The trials of the installation beside another system were run again on the work branch's local commit with the review points repaired: all right (details in T2351).
- 2026-12-29T07:22Z The work is in image 25, whose full run follows once image 24 is on main. Nothing is asked of an agent until then.
- 2026-12-29T09:02Z Image 25's full run is under way (run 52484854570), the installer's own test groups among it.
- 2026-12-29T11:15Z In image 25, whose second full run is going (52508090870). Nothing else is open until it has ended.
- 2026-12-29T12:55Z Image 25 is on main, with the installer's engine beside another system and its tests. Next, an agent tries both systems with protection at start-up switched on.
- 2026-12-29T12:55Z checked: The engine installs into partitions it is given, on a disk that holds another system, and a test shows that nothing of the other system changed
- 2026-12-29T12:55Z On image 25: beside a stand-in for Windows, our installer changed nothing outside the partitions it was given, also when it was cut off in the middle. The other system still started by its own entry.
- 2026-12-29T12:59Z started
- 2026-12-29T13:03Z A test for both systems starting with Secure Boot on beside another system (stand-in for Windows, throwaway keys) is written; a first trial runs on virtual firmware.
- 2026-12-29T14:30Z Both systems start with Secure Boot on, on virtual firmware with a stand-in for Windows and throwaway keys: same disk and second disk, before and after an update and going back; registers 4, 7 and 11 equal from our list and from the firmware's.
  - The installer does not yet write the keys or the start entry for this; the test writes them. With the other maker's keys alone, ours is refused.
  - The test is on a work branch (I21, part IW), for the coordinator to read.
- 2026-12-29T14:31Z In a virtual machine with Secure Boot on, our system and a stand-in for Windows both start, before an update, after it and after going back, on one disk and on two. The test writes the keys and the start entries itself.
  - The installer does neither yet, so the point stays open: two tasks of their own now.
  - The test goes in with image 29.
- 2026-12-29T16:11Z Goes on in two tasks of its own: T2624 (our entry in the computer's start list; built, in image 29) and T2625 (our start-up keys beside Windows; being built). The test that both systems start is in image 29's suite and first runs whole there.
- 2026-12-29T17:51Z Goes on in two tasks: the start list beside another system (T2624, in image 29) and the start-up keys beside Windows (T2625, last points being built, image 30).
- 2026-12-29T19:33Z Coordinator: the installer's part beside another system goes on with T2624 (our place in the computer's start list, image 29) and T2625 (our start-up keys, image 30). It is looked at again on image 30.
- 2026-12-29T21:13Z Nobody works on this now: it waits for images 29 and 30, which carry its two parts (T2624, T2625). Then both are looked at together on image 30. A trial beside a real Windows still needs a person at the computer.
- 2026-12-29T21:13Z assigned: os-coordinator
- 2026-12-29T21:24Z blocked: Waits for images 29 and 30, which carry its two parts (T2624, T2625). A trial beside a real Windows needs a person at the computer.
- 2026-12-30T04:22Z Image 30 has our start-up keys beside those of Windows. Left: both systems start on a real computer with the protection on.
- 2026-12-31T04:34Z blocked: Needs a person beside a computer with a real Windows, and the Mac's half.
