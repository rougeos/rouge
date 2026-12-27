---
id: T2016
title: Installer: read the whole stick before the disk is erased
status: done
owner: t1759-installer
area: os
created: 2026-12-27
updated: 2026-12-27T16:30Z
parent: T1759
---

## Goal

The installer reads everything it is going to copy from the stick before it erases the disk.

Today a stick whose flash has gone bad is found out only while the system is being copied. The disk is empty by then, and the person has neither the old system nor the new one.

The check covers whichever system is to be installed, the stick's own or the one for Nvidia cards. It can run from the moment the stick starts, while the person answers the setup's questions, so that nobody waits for it.

## Done when

- [x] A stick with one damaged file, in either system, is refused before anything is written, and says that it must be made again
- [x] The check runs while the person answers the questions; the time it adds after that is measured on a slow stick
- [x] It works with 1 GiB of memory

## Log

- 2026-12-27T10:41Z assigned: t1759-installer
- 2026-12-27T10:41Z started
- 2026-12-27T10:48Z The design is written and with the coordinator; nothing is built yet.
  - Tried on a small disk: after one flipped byte the kernel still gives the file's old digest when asked, and refuses only when the file is read. So everything has to be read once, before the erase.
  - The real sizes: 3.07 GB for the standard system, about 3.8 GB where the one for Nvidia cards is needed.
  - Calculated from assumed speeds, not measured: about 40 s from an ordinary USB 3 stick, 2 minutes and more from a USB 2 one.
- 2026-12-27T10:49Z The design is accepted: every byte is read layer by layer, idle priority, from the screens' first call; Start waits for it. Both systems are copied the same way and compared with the signed digests before the erase. The three new uses of the interface are with Kit.
- 2026-12-27T10:49Z The design is accepted. The building starts: first a trial that the store gives the stick's own system by its digest, then one way of copying for both systems. Both are compared with the signed digests before the erase.
- 2026-12-27T10:51Z Kit and Apps agree to the three uses of the interface. The session is not copied into memory: nothing is erased before every byte was read.
  - Still to answer in this task: what a person sees when the screens' own program ends because the stick is damaged. It has to be a sentence, not an empty screen.
- 2026-12-27T11:14Z Built: the stick is read whole before a disk is erased, and both systems are copied the same way. Unit tests pass on macOS and Linux. The screens' stand-in plays the three cases of a damaged stick. Tests in a virtual machine come next.
- 2026-12-27T11:24Z The new tests run against the image from before this change first (run 52100141892), to see it erase the disk. The run with the new image follows.
- 2026-12-27T11:51Z Run 52100141892, new tests on the old image: with one flipped bit the disk was erased, the failure was told as the copy's, and the next disk was offered. Of the 39 s of the last check, 38 were the room for the file system's metadata on a 62 GB disk. The new image is being built and tested.
- 2026-12-27T12:47Z Run 52104220443 (image and all updates parts): all green but I17
  - I16: the stick is read whole before the erase, 4.2 GB in 27 s; the installation is 76 s in all.
  - I18: damage in the second system alone is told where that system is needed, and not elsewhere; 1 GiB of memory is enough.
  - I17: the damaged stick was found and the disk held bit for bit what it held, but the plan of a quick person failed instead of answering.
  - Cause: the store was asked for the composefs digest by the config's digest, and then it reads every layer whole. By the system's name it does not. Repaired in 9151cbcf5; I17 now also wants the plan within a minute. Run 52110680062.
- 2026-12-27T13:32Z Run 52110680062: the repair holds, and two faults of the tests' own code are left
  - The plan answers in 1 to 2 s while the stick is read. I17 on a damaged stick: Start waits with a percentage, the damage is told after 135 s, nothing was erased. I18 passes, and every other part.
  - I16 hid every name of the store, also the running system's. Now only the second system's.
  - I17's check of the waiting Start was ok but not counted: the host's pattern reads no capital letter.
  - Part IG runs again on the same image.
- 2026-12-27T14:03Z checked: A stick with one damaged file, in either system, is refused before anything is written, and says that it must be made again
- 2026-12-27T14:03Z checked: It works with 1 GiB of memory
- 2026-12-27T14:03Z Run 52116134751, part IG again on the same image with the two tests repaired: all green
  - I17: a plan after 1 s, Start waits with a percentage, the damage is told after 137 s, and the disk holds bit for bit what it held.
  - I16: 4.2 GB read in 29 s, then the erase; 101 s in all.
  - I18: with 1 GiB of memory, 512 MiB stay available at least.
  - On a virtual stick of 30 MB/s the whole reading takes 144 to 148 s. That is the longest a quick person waits there; the less, the longer the questions take.
  - Small reads from that stick take up to 0.1 s while it is read, and a timer is not late. Whether the screens show it is for a real slow stick to say.
  - The work is on base/stick-check, ready for the coordinator's review. Not shown: a real slow stick, and the screens, which are still a placeholder on the stick.
- 2026-12-27T15:43Z blocked: Built, read and green on its own branch. It is in the twelfth joint branch (run 52128091572); after that landing the worktree goes and the coordinator closes it.
- 2026-12-27T16:27Z On `main` with the twelfth joint branch: a stick with a damaged file is refused before anything is written, and says that it must be made again. Left: the time it adds on a slow stick.
- 2026-12-27T16:29Z checked: The check runs while the person answers the questions; the time it adds after that is measured on a slow stick
- 2026-12-27T16:29Z The time that the check adds is measured, on a virtual USB stick held to 30 MB/s (tests I17 and I18, on a hosted runner)
  - The whole reading of 4.16 GB took 148, 145 and 144 s in three runs. It begins with the screens' first call.
  - So a person who takes two and a half minutes or more for the questions waits for nothing. One who is quicker waits for the rest; at worst, with no question answered, for all of it.
  - The plan answers after 1 to 2 s meanwhile.
  - The test image is larger than the product's system. A real slow stick was not tried.
- 2026-12-27T16:30Z done

## Result

On main with the twelfth joint branch (2026-12-27). The installer reads the whole stick while the person answers the questions, and refuses a damaged one before anything is written. On a stick of 30 MB/s the reading of the larger test image takes about two and a half minutes; nobody waits for it when the questions take that long. A real, uneven stick is not tried yet.
