---
id: T1561
title: Installer, stage 2: the stick's own mode, and the service behind the screens
status: done
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-27T00:21Z
parent: T1558
---

## Goal

A USB stick that starts into an installer and nothing else, and a small service that does the work.

The screens a person sees talk to that service. They never touch a disk themselves. The service takes only a few fixed requests: look, plan, start, follow, restart.

It is the second stage of the installer's design (T1558), after the engine (T1559). It needs no answer from the owner. The screens are the fourth stage.

## Done when

- [x] The stick starts into its own mode: no sign-in, no shell, no remote access, no update service
- [x] A whole installation runs through the service with the network cut, driven by a test program
- [x] Only the installer's own screens may talk to the service; every other caller is refused
- [x] A disk that changed between the plan and the start is not touched
- [x] If the screens die, the installation goes on and they can join it again
- [x] A disk that held an encrypted Linux, or one of several disks that belong together, gets a clear answer and no dead end
- [x] The mode leaves room for trying the system from the stick (D511)
- [x] Read by both outside readers before it merges

## Log

- 2026-12-25T20:09Z From reading stage 1: a disk that held Linux with encryption or LVM is refused today, closed or not, and told to be dealt with outside the command. Many people's Linux is installed that way, so for them it is a dead end. This stage gives each disk one of three verdicts: may be erased; may be erased, with one sentence that names what is on it; not offered, with the reason.
  - First step: one page with the service's requests, its rights and what the stick's mode starts. The OS coordinator reads it before anything is built.
- 2026-12-25T20:16Z started
- 2026-12-25T20:20Z The page asked for is written, for the coordinator to read before anything is built: build/t1561/page.md (weaknesses apart, in private.md).
  - Tried in my own VM: what LVM, md, btrfs and LUKS say about a set from one disk, without assembling it; an md set assembles by itself as soon as udev sees its members, so the stick's mode has to stop that.
  - For the coordinator to decide: a disk that is one of several in a set is recommended to be erasable with a strong sentence; and the service checks its caller by user id, not with rouge-peer.
- 2026-12-25T20:20Z blocked: The one page (build/t1561/page.md) waits for the OS coordinator's reading; nothing is built before it.
- 2026-12-25T20:21Z unblocked
- 2026-12-25T20:21Z The plan is read and accepted by the OS coordinator, with these rulings.
  - A disk that is one of several in a set may be chosen: with a sentence of its own and one more tick on the screen. A refusal would be a dead end. The command in the test image keeps refusing them.
  - Only a set made by the computer's firmware is not offered, with the way out: the firmware's settings.
  - What stays off on the stick is told in one list of what may run, not in a list of what may not. A new unit is off there until somebody adds it.
  - The service talks to the screens' own user and nobody else, the administrator's account included.
  - First comes the trial with two boot images of one system. Nothing else is built on it before that has started a disk.
- 2026-12-25T20:22Z The page is accepted with eight rulings; starting piece a (the two-boot-image trial with Secure Boot on, in my own VM).
- 2026-12-25T20:26Z Piece a passed, in my own VM with Secure Boot on: a second boot image (rouge.installer=1) in place of the normal one on the stick starts; rouge-install --from-self from it installs onto a second disk; that disk starts, its boot image byte for byte the normal one, without the argument. The page is brought in line with the rulings.
- 2026-12-25T20:32Z Pieces b and c are committed on base/installer-stick: the program split in three parts with no change of behaviour, and the verdicts (sets of disks included), unit tests seen red. Verdicts tried on eleven real disks in my own VM.
- 2026-12-25T20:46Z Pieces d and e are committed on base/installer-stick and pushed (run 51845616253: update tests, lint, aarch64 image).
  - d, tried on a running TEST system in my VM: a whole installation through the service; root refused; a changed disk refused; the service killed mid-copy leaves a failed state, an unfinished disk, no mounts, and a new plan installs.
  - e: the target, the generator with its list of what may run, a placeholder screen. The mode itself is tried once this run's image is there.
- 2026-12-25T20:55Z Corrections A to C are written and their unit tests seen red. Measured on a normal start: the generator as shell 0.5 ms, a Python one 8.8 ms.
- 2026-12-25T21:34Z The setup screens' user is a service of its own (services/setup, number 855; 854 is base/leave's). sources now fails a user without a number. Not pushed yet.
- 2026-12-25T21:37Z Run of pieces a to e: the images and all update tests pass; lint fails on both processors on the setup user's register row, fixed locally.
- 2026-12-25T22:11Z Trial of the mode: /etc is transient on the image, so the branch's files are laid into a copy of the run's image and sealed locally; building.
- 2026-12-25T22:44Z Trial of the mode: it starts and Probe is right. The install ran out of space: bootc put its copy of the layers (over 4 GB) in the stick's memory, not on the target disk. A fix in the engine is being tried.
- 2026-12-25T23:01Z With the fix, the install in the mode ends installed on a 4 GiB VM: memory in use grew by about 440 MiB, memory-backed file systems by nothing. A smaller machine is being tried.
- 2026-12-25T23:11Z Smallest memory tried: an install in the mode ends installed on a 1 GiB VM, so the refusal is under 900 MiB (to be measured again with the screens). A mount that fails: the stick says it cannot start and powers off.
- 2026-12-25T23:13Z Correction of the space finding: the over 4 GB was my trial image, squashed into one layer. With the image's own layers the old call held 874 MiB in memory; with the fix, nothing. The new I4 check reads red on the old call.
- 2026-12-25T23:16Z Pushed pieces a to e with the corrections; images, update tests and lint are running. Next: the second boot image and I9.
- 2026-12-25T23:29Z Second boot image, stick maker and the I9 update-test part written; trying the stick's own script in a local VM before the push.
- 2026-12-25T23:53Z Run of pieces a to e (51862961199): all passed but update part I, whose test disk failed to install on the runner (bootc: 'Expected pipeid for FinishPipe' importing a layer). Pushed pieces f and g.
- 2026-12-26T00:14Z Disk space: removed this task's trial disks and trial VMs (about 59 GB, plus 11 GB of its cached sealed disks).
- 2026-12-26T00:30Z Run 51867108011: all other parts pass, part I among them; the new part IS failed on three faults of the test itself (a console unit not listed, md members too small to be offered, the unit's own folder counted as a mount). Fixed and pushed.
- 2026-12-26T01:07Z Pieces f and g done: run 51871121140 (5a260b45e) is green, every update part with I9 among them, and lint on both. Ready for the two outside readings; the last run before a merge is still to be made with no words.
- 2026-12-26T01:27Z checked: The stick starts into its own mode: no sign-in, no shell, no remote access, no update service
- 2026-12-26T01:27Z checked: A whole installation runs through the service with the network cut, driven by a test program
- 2026-12-26T01:27Z checked: Only the installer's own screens may talk to the service; every other caller is refused
- 2026-12-26T01:27Z checked: A disk that changed between the plan and the start is not touched
- 2026-12-26T01:27Z checked: If the screens die, the installation goes on and they can join it again
- 2026-12-26T01:27Z checked: A disk that held an encrypted Linux, or one of several disks that belong together, gets a clear answer and no dead end
- 2026-12-26T01:27Z checked: The mode leaves room for trying the system from the stick (D511)
- 2026-12-26T01:27Z Read whole and accepted, with the evidence of its run (51871121140, green): the stick starts under Secure Boot with no network, runs and listens to nothing but its list, refuses every caller but its own screens, and what it installs starts by itself.
  - Killed in the middle of the copy, it leaves nothing running and an unfinished disk, which a new installation takes.
  - With a mount that fails, or with its list empty, it says that it cannot start and switches off, with no shell.
  - To settle at the merge: the stick's boot image must name the same version as the image's own (T568 came to main meanwhile).
- 2026-12-26T01:27Z blocked: Both outside readings, and the pieces before it (T1521, T1559)
- 2026-12-26T02:34Z The first outside reading of the installer (engine, service and stick) is done. Its points are being repaired on base/installer-stick, the engine's too, so T1559 and T1561 land together. The second reader follows.
- 2026-12-26T03:29Z Review points repaired; pushed to base/installer-stick, waiting for the run.
- 2026-12-26T03:35Z The first outside reading's points are repaired (731bd85cc), and the coordinator has read the whole change and accepts it.
  - An installation that was cut short can no longer be started, not even by accident: the disk gets its final type and name together in the last write. A test starts a copy of the disk after each cut.
  - Stopping the service stops the installation cleanly.
  - A disk that hangs no longer holds up the others.
  - Left: the test run (51890560441), the second outside reading, and landing after the joint branch.
- 2026-12-26T04:59Z Review points repaired; run 51895628189 on base/installer-stick is green.
- 2026-12-26T05:00Z Read and accepted by the coordinator, with its run (51895628189 on 568a9fbb1: 51 checks, none failed). Every point of the first outside review is repaired.
  - The finished disk starts by itself, 13 seconds to the sign-in. None of the three disks cut on the way starts.
  - Before it lands with the first stage (T1559): the second outside review, a merge with what is on main by then, and one full run.
- 2026-12-26T05:00Z blocked: Finished. It waits for the second outside review (T1487) and lands after the joint branch (T1521), together with T1559.
- 2026-12-26T11:32Z Swap size (D426) added to base/installer-stick at 15365950a; run 51941568458.
- 2026-12-26T12:31Z Two test failures of run 51941568458 repaired at 3dd1e0218; run 51947908857.
- 2026-12-26T13:15Z Run 51947908857 (3dd1e0218) is green. Review points repaired at e030e3156, pushed with [updates]; run to follow.
- 2026-12-26T13:56Z Run 51952886517 (e030e3156, review points repaired) is green.
- 2026-12-26T19:04Z unblocked
- 2026-12-26T19:04Z Next to land. Its branch takes the second joint branch in now, so that one full run is all that is left once that one is on main.
- 2026-12-26T19:04Z Merging base/joint-2 (389192538) into base/installer-stick; nothing pushed.
- 2026-12-26T19:06Z base/joint-2 merged into base/installer-stick locally; source checks and unit tests pass. Not pushed.
- 2026-12-26T19:07Z The merge with the second joint branch is read and accepted (local). A disk without room for its file system's own bookkeeping now fails the installation, in words of its own.
  - Being added: the list of notes for the screens, and a stand-in of the service with made-up disks, so that the screens can be built without a stick.
- 2026-12-26T19:10Z Note codes listed in the interface, a stand-in service for the screens, sleep services held out of the stick's list. Committed locally, not pushed.
- 2026-12-26T19:10Z The notes for the screens are listed in the interface, and the stand-in with made-up disks is written, read and tried by the coordinator (2c4d6d525, local). Kit and Apps have its command.
- 2026-12-26T19:17Z Apps has gone through the stand-in with every disk and all seven endings, and it holds (T1758). Their screens match a state to its plan by the plan's id and never repeat Start by themselves.
- 2026-12-26T20:44Z blocked: Built, read and accepted. It lands in the joint branch with the signature rule and the desktop's thirty-first build; no agent is on it now.
- 2026-12-26T21:09Z blocked: The joint branch base/joint-6 (installer, signature rule, the desktop's thirty-second build) is in its full run, 52009046582.
- 2026-12-27T00:21Z checked: Read by both outside readers before it merges
- 2026-12-27T00:21Z Both outside readings are done and their points were repaired before the merge (e030e3156). One of the two readers left out the question who may call the service; that part was read by the other one and by a fresh reader of ours.
  - The full run of the joint branch, 52017867956 on 044cf6c97: 61 jobs, 335 tests passed, none failed.
- 2026-12-27T00:21Z done

## Result

The stick starts into its own mode, and a service writes the disk for the screens to come. It is on `main` with the first stage (T1559).

Left for later stages: the screens, one stick for both systems (T1759), installing beside another system (T1619).
