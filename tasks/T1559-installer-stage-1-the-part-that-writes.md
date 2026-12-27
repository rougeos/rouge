---
id: T1559
title: Installer, stage 1: the part that writes the disk
status: done
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-27T00:21Z
parent: T1558
---

## Goal

The installer's engine, the part that writes the disk, is safe to use for people who are not us.

Today it is a command in the test image. It checks the disk well, but an installation that is cut in the middle is not recognized, and some refusals show the words of another tool.

It is the first stage of the installer's design (T1558). It waits for nobody.

## Done when

- [x] A disk whose installation was cut is recognized as unfinished, and a new run starts it again
- [x] Before the one point where the person agrees, nothing on any disk has changed: a test compares the disks
- [x] The power is cut at each step in a test: the old disk is whole before that point, and unfinished or done after it
- [x] A computer without a working security chip is refused before anything is written
- [x] An installation without a network starts with Secure Boot on, and the updater finds nothing to fetch
- [x] Every refusal is one plain sentence

## Log

- 2026-12-25T17:31Z started
- 2026-12-25T17:36Z Code of the engine written (worktree build/worktrees/installer, branch base/installer), unit tests pass on the Mac; next a trial in a VM of my own, then the tests I4 to I8.
  - One change of order from the design: the new table (root named rouge-incomplete) is the FIRST write, and the discard comes after it, on the new partitions. With discard first, a cut between the two left a disk that says nothing.
  - Who installs without a security chip today: os/tools/mac-vm does not use rouge-install (it starts the disk image); the updates tests give the installer a software TPM; the Mac variant is installed from macOS, not by this command; the lab machine has a firmware TPM. Left: a PC or a VM without a TPM 2.0 given the TEST image. They now pass --without-chip; the default is the product's (refused).
- 2026-12-25T17:45Z Tests I4 to I8 written as a part of their own in the updates workflow (IC), os/docs/install.md updated; unit tests, service-check sources, the source self-tests and os/tests/test_*.py pass on the Mac. The trial in my own VM waits for the Mac's build lock.
- 2026-12-25T17:53Z Pushed base/installer 05d240c76 (tests named: updates only); run 51824962383 started.
  - A trial in my own aarch64 VM passed: a whole install onto a disk with Linux contents; a marked disk told as unfinished and installed again; swap last with our own type; a chip with a password on its owner refused; discard on an NVMe disk.
  - Found: this image's util-linux (blkid) names NOTHING where two signatures contradict each other, so today's command takes such a partition as empty, and its refusal that names a wipefs command is not reached that way. The new code asks wipefs then, so a storage-set member among them is still refused.
  - Unit tests: each new check seen red once with the behaviour taken out.
- 2026-12-25T19:00Z Run 51824962383 (updates only): every part green but the new one (IC), which failed on faults of the test itself; part I kept its 19.3 min.
  - Second run of IC alone (51831034200): all reached checks pass but the last cut and the refusal of an update's download.
  - Finding for stage 5: a disk cut after the whole system was installed and before the last write STARTS, although its root is still named rouge-incomplete (seen in the VM: the firmware took it instead of the stick).
- 2026-12-25T20:06Z checked: A disk whose installation was cut is recognized as unfinished, and a new run starts it again
- 2026-12-25T20:06Z checked: Before the one point where the person agrees, nothing on any disk has changed: a test compares the disks
- 2026-12-25T20:06Z checked: The power is cut at each step in a test: the old disk is whole before that point, and unfinished or done after it
- 2026-12-25T20:06Z checked: A computer without a working security chip is refused before anything is written
- 2026-12-25T20:06Z checked: An installation without a network starts with Secure Boot on, and the updater finds nothing to fetch
- 2026-12-25T20:06Z Built and tested; branch base/installer at 425f8b319, not merged.
  - Green: run 51824962383 (updates named) passed every part but the new one; part I 19.3 min, unchanged. The new part IC (I4 to I8) passed by itself in run 51834215772, 18 min, on that run's images; the installer in them is the final one.
  - Each check seen red once: runs 51834123094 and 51838778898, and the unit tests with each behaviour taken out. Not seen red: I8's start and Secure Boot lines.
  - The history holds red-check commits and their reverts: squash or leave as they are at the merge.
  - The full run with no job named is still to do before a merge, after base/joint-1 has landed.
  - Box 6 (one plain sentence) left unticked: true by reading each refusal and failure path, but no test counts sentences.
- 2026-12-25T20:09Z Read whole by the OS coordinator, with its two departures from the design. Both accepted: the new table is the first write, and signatures that contradict each other are read a second way.
  - Three corrections before the merge. The chip is tested with the request the installed system makes at its first start, through the same program, in place of a different kind of key. The guide no longer says that a discard makes the old contents gone for good: a disk is told, and what it does is its own. The guide says what a cut inside the first write can leave.
  - The history stays as it is, red checks and their reverts included.
  - The next full run is after base/joint-1 has landed. No run before it for these corrections: the unit tests and a trial in a virtual machine cover them.
- 2026-12-25T20:16Z checked: Every refusal is one plain sentence
- 2026-12-25T20:16Z The coordinator's three corrections are on base/installer (no run; the full run comes after base/joint-1 has landed).
  - The chip check now runs the machine area's own keeper: derive twice with a label of its own (with a random part), 32 bytes and the same; the output is never logged or kept. The tpm2 commands of its own are gone.
  - Calling derive on a running system: its only other caller is machine-secret, from rouge-machine-area, which holds /run/rouge-machine-area.lock; the check takes the same lock, so the two never run at once.
  - Unit tests pass, the new ones seen red (no lock, derived once, answers or length not compared). In my own VM: a working chip goes on to the question, no chip and a password on the owner are refused, --without-chip goes on without a chip.
  - What is promised about a discard and about a cut inside the first write is corrected in os/docs/install.md, the program's text and the test's title.
  - Box 6: every refusal and failure sentence read again.
- 2026-12-25T20:21Z Corrections read and accepted (6f4988fbf). The chip is now asked through the installed system's own program, under the same lock. Ready; waits for base/joint-1, then one full run.
- 2026-12-25T20:21Z blocked: Ready. Lands after the joint branch (T1521), which waits for the second outside reader (T1487).
- 2026-12-26T02:34Z The first outside reading is done; its points are repaired on base/installer-stick (T1561), and the two land together.
- 2026-12-26T11:30Z The size of the swap partition is decided (D426): as large as the computer's memory, between 8 and 32 GB, none on disks under 128 GB. It is added to the branch before the outside reading.
- 2026-12-26T14:02Z The repairs of the outside reading are done and green (run 51952886517 on e030e3156: all update parts). It lands after the joint branch, with a full run then.
- 2026-12-26T14:02Z The coordinator has read the repairs whole (e030e3156) and accepts them.
- 2026-12-26T19:04Z unblocked
- 2026-12-26T20:44Z blocked: Built, read and accepted. It lands in the joint branch with the signature rule and the desktop's thirty-first build; no agent is on it now.
- 2026-12-26T21:09Z blocked: The joint branch base/joint-6 (installer, signature rule, the desktop's thirty-second build) is in its full run, 52009046582.
- 2026-12-27T00:21Z done

## Result

The part that writes the disk is on `main`. The full run before it, 52017867956, passed every test, the cut installations among them.
