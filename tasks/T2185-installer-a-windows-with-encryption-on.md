---
id: T2185
title: Installer: a Windows with encryption on another disk is not locked out
status: done
owner: t1876-into
area: os
created: 2026-12-27
updated: 2026-12-28T06:04Z
parent: T1558
---

## Goal

Someone installs the system on one disk of a computer that also has Windows on another disk. Windows must still open afterwards without a surprise.

Windows encrypts its disk by default on new PCs, and the key hangs on the computer's start-up protection. Our installation changes that protection, so Windows then asks for a 48-digit recovery key. A person who does not have it at hand has lost their files.

Today's installer says nothing about it, and on one path it advises to clear the security chip, which would lock such a Windows for certain.

Found while designing the installation beside Windows (T1619, `build/t1619/design.md`, sections 1 and 8). It does not wait for that design's answers: it concerns the installer we have.

## Done when

- [x] The stick finds an encrypted Windows volume on any disk of the computer, and does not change the start-up keys while its protection is active: it says what to do in Windows first and stops with nothing written, unless the person confirms that they have the recovery key or need nothing on that drive
- [x] The advice to clear the security chip is never given while such a volume is in the computer
- [x] The page for people says it before the firmware's keys are cleared, because our stick starts only after that
- [x] A test with made-up volumes: active, paused, without a key, damaged, and none

## Log

- 2026-12-27T20:15Z started
- 2026-12-27T20:31Z Built and pushed on base/encrypted-windows, unit tests green.
  - The stick reads the header of drives that Windows encrypted on every disk, with no key and nothing mounted. Protection on, no recovery key, or a damaged header: it stops, and goes on only after a yes that names the disk.
  - Paused: it goes on, and every ending says last to start Windows once.
  - A damaged header hides such a drive from the usual tool (blkid), so the first sector is read directly.
  - Compared with cryptsetup on 18 volumes that Windows made: the same answer each time. None of them hangs on a security chip.
- 2026-12-27T20:35Z Repaired after reading it again: every encrypted drive of a disk counts. With C: paused and D: still on, the pause was forgotten in the last words.
  - The run on the branch goes on with the update tests and the lint.
- 2026-12-27T20:38Z Three points of the coordinator's reading are in, not pushed yet: the run in progress ends first.
  - How to start Windows once is said (the computer's own start menu). A drive of another computer can be unplugged. To Go drives with the second id are read too.
- 2026-12-27T21:11Z The check that was red once in lint (aarch64), a percentage of 66 where it wanted 70: the check was wrong, not the installer.
  - Watch sends the newest state, so a watcher that wakes late misses what came between. Shown red with a watcher 10 ms late; right now up to 300 ms, with no longer wait.
  - On the branch as a commit of its own, not pushed yet.
- 2026-12-27T22:07Z Run 52167741928 on 5794cd29d is green in every job. On the real stick in a virtual machine the three new checks passed:
  - protection on: nothing starts without the yes, in the service and in the command
  - protection paused: it is said
  - no word of Windows once its disk was erased
- 2026-12-27T22:07Z Pushed 528f131ba, run 52178643999 has begun. It adds how to start Windows once, that a stranger's drive can be unplugged, To Go drives with the second id, and a repair of the installer's test that failed when its watcher woke late (T2016).
- 2026-12-27T22:08Z reworded item 1 of 'Done when'; it was: The stick finds an encrypted Windows volume on any disk of the computer, and does not change the start-up keys while its protection is active: it says what to do in Windows first and stops with nothing written
- 2026-12-27T22:08Z The first version's run is green in all 37 jobs (52167741928). The repaired head is pushed and has its own run (52178643999).
  - Both outside readers read the whole change now.
  - Then it goes into the fifteenth joint branch.
- 2026-12-27T22:26Z Both outside readers have read the change with the stick's check before it. Their points were judged and the ones that hold are being repaired; it lands after that.
- 2026-12-27T22:30Z Outside reviews read; review points being repaired on the branch, tests first.
- 2026-12-27T22:42Z Review points repaired and pushed, 812adfe41. New tests were red against the code before and are green now, on the Mac and on Linux; the checks of the sources pass. The run of 528f131ba ends with this push; the new one covers the same jobs.
- 2026-12-27T23:17Z Kit and Apps know what changes in the installer's interface, before it lands.
- 2026-12-27T23:26Z The run on the repaired branch is green in every job, 37 of 37.
  - One addition before it lands: a warning about a disk also carries that disk's number, so that two disks of the same size without a name are told apart.
- 2026-12-27T23:26Z Run 52182851887 on 812adfe41 is green in every job that ran.
  - On the real stick a disk with a Windows drive that comes after the plan is refused at Start, with the target unchanged.
  - Next, from T2242: each note about Windows gets the disk's id, so that a screen can tell two disks without a name apart.
- 2026-12-27T23:31Z Pushed dc347a933: each note about Windows carries disk, the Disk.id of its disk as a string, and the sentences name the disk as the kernel does.
  - The stand-in has --unnamed both and --unnamed second: two more disks of one size without a model or a serial.
  - Unit tests: 10 new checks for the service, red without the field where they ask for it; engine 732 and service 259 on Linux, none failed.
  - The run on GitHub is going.
- 2026-12-27T23:31Z checked: The stick finds an encrypted Windows volume on any disk of the computer, and does not change the start-up keys while its protection is active: it says what to do in Windows first and stops with nothing written, unless the person confirms that they have the recovery key or need nothing on that drive
- 2026-12-27T23:31Z checked: The advice to clear the security chip is never given while such a volume is in the computer
- 2026-12-27T23:31Z checked: The page for people says it before the firmware's keys are cleared, because our stick starts only after that
- 2026-12-27T23:31Z checked: A test with made-up volumes: active, paused, without a key, damaged, and none
- 2026-12-28T00:19Z Run 52188491428 on dc347a933 is green in every job that ran.
  - On the real stick the plan's note carries the same disk number as the list.
  - The disk that was taken out and put back came back under the same kernel name with a new number, and Start was refused.
- 2026-12-28T00:19Z Run 52188491428 on dc347a933 is green, read by the coordinator: a disk taken out and put back between the plan and the start has a new number, and nothing is installed (DiskChanged). Integrity, accounts and aarch64 have not run on this head; they run with the sixteenth joint branch.
- 2026-12-28T00:19Z blocked: Accepted; lands with the sixteenth joint branch.
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The installer finds an encrypted Windows volume on any disk and says what to do in Windows first.
