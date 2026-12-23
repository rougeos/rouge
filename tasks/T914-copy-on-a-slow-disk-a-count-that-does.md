---
id: T914
title: Copy: on a slow disk, a count that does not stand still
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T20:09Z
parent: T847
---

## Goal

A copy counts what reached the disk, in steps of 16 MiB (T847). The slower the disk, the longer the count stands still between two steps: up to 1.6 s was measured at 20 MB/s on exFAT, and at 5 MB/s it should be several seconds.

Files takes its speed over the last two seconds (T911). On such a stick it would show 0 and then a jump, again and again, while the copy is going well.

The way to try: let the step follow the speed of the disk. It is as much as the disk writes in about 0.2 s, at least 1 MiB and at most the 16 MiB that a fast disk needs (T847: smaller steps cost 6 to 10% on btrfs with text, and nothing at 20 MB/s).

It comes on top of T847, which lands as it is (kit coordinator, 2026-12-23).

## Done when

- [x] Measured at 5 and at 20 MB/s, on exFAT and on ext4, and on fast btrfs and ext4: the time against a plain copy, the longest time the count stands still, and when each count arrives
- [x] On a disk that is writing at 5 MB/s or more, the count never stands still for more than about half a second, and the copy takes at most about 5% longer than a plain one
- [x] Apps have the series of counts, to replay in the checks of the speed meter of Files
- [x] README, changes.md and the checks say how the count moves on a slow disk

## Log

- 2026-12-23T16:33Z The measurement is written and its run goes: 51383030678, on kit/t914-measure at 86928861b, a branch that is not to land.
  - Ways: a plain copy, steps of 16 MiB, and steps that follow the disk (what it wrote in the last 0.2 s, 1 to 16 MiB).
  - Disks: exFAT and ext4 at 20 and at 5 MB/s, fast btrfs and ext4. Read for each: the time, the longest time the count stands still, and when each count came.
  - From a dry run against a pretend disk with a queue without end: there the count never stood still, not even with 16 MiB steps. So the pauses should come from the disk's queue being full while a step is handed over. The run prints the size of that queue.
- 2026-12-23T17:06Z Read hosted run 51383030678. Its unit part failed through my measurement and not through the code: a wait for the system's device list hung, and the step's four minutes ran out. The step's log was kept, so what came before that can be read.
  - Fast disks: steps that follow the speed cost the same as steps of 16 MiB. btrfs 16% faster than plain, btrfs with text 5% slower, ext4 7% faster.
  - exFAT at 20 MB/s: the count stood still for up to 1.58 s with 16 MiB, 0.76 s with steps by speed. Better, and over the aim of half a second.
  - Not measured: 5 MB/s, and ext4 on a slow disk.
  - Why 0.76 s: that disk ends newer writes before older ones. Then the count catches up in one go, the speed looks too high, and the next step comes out too large.
  - A small simulation of such a disk gives 1.61 s and 0.90 s for the two, close to what was measured.
  - The remedy: take the slower of two speeds, the last step's and the whole copy's. In the simulation no disk from 5 to 400 MB/s then stands still for more than 0.4 s.
  - A second measurement goes, with that rule, and with a disk that has the queue of a USB stick.
- 2026-12-23T17:31Z Hosted run 51389875054, the second measurement, stopped at the same place as the first, again through my measurement. The log was kept.
  - Fast disks with the new rule: btrfs 16% faster than plain, btrfs with text 3% slower, ext4 5% faster. That part is answered.
  - Why both hung: the kernel's test disk may write a number of bytes every 20 ms, 105 KB at 5 MB/s, and puts a larger write back for ever. A full write is 127 KB. Read in the kernel's source (null_blk, 6.17).
  - The same putting back is why newer writes ended before older ones on it.
  - A third measurement goes, the slow disks alone, with writes of 32 KB. The change to the copy is written and committed on my side only, ea2dc6619, not compiled.
- 2026-12-23T17:36Z The change's first compile, hosted job gh-51395329242 at ea2dc6619 (a trial, nothing lands on it): passed.
  - File checks 89 of 89, the copy's 30 times more without a failure.
  - Eight faults put in on purpose, each caught by name: four in the waiting and counting, one in the last step, and three in the rule for the step's size.
  - On that runner's fast disk the steps went 1, 1, then 16 MiB: a fast disk reaches the large step at the third.
  - Not covered by a check: a step that never grows. It would cost time on btrfs with text, and the count would still be right.
  - Still open: whether the pauses are under half a second on slow disks. That is the third measurement, run 51395215972.
- 2026-12-23T17:53Z Hosted run 51395215972, the third measurement, gave no figures: each of the six measurements ended at once, without a word. The new thing in that line was a time limit started inside the container; I took it out, and did not prove that it was the cause.
  - What it did show: the two disks at 5 MB/s were made and mounted without a hang, so the smaller writes were the right repair.
  - The fourth goes. Three of the four runs lost their answer to a mistake in my measuring script, about 25 minutes each.
- 2026-12-23T18:02Z T847 is on main, f8ba2233b, and main is merged in here, locally: only copy.rs differs from main, and it is the one that was compiled. The apps coordinator is told that T847 landed.
- 2026-12-23T18:19Z Read hosted run 51399789469, the fourth measurement: the aim is met on all six slow disks. The longest time the count stood still, with steps of 16 MiB and then with steps by speed (medians of two rounds):
  - exFAT with a stick's queue: at 5 MB/s 5.1 s, now 0.41 s; at 20 MB/s 1.70 s, now 0.22 s.
  - exFAT with a queue of 64: at 5 MB/s 4.95 s, now 0.27 s; at 20 MB/s 1.66 s, now 0.22 s.
  - ext4: at 5 MB/s 1.61 s, now 0.40 s; at 20 MB/s 0.43 s, now 0.41 s.
  - The time of a copy: from 6% less to the same as a plain one. On fast disks from 16% less to 3% more (run 51389875054).
  - The count was ahead of the disk by at most 0.1% of the file.
  - Not measured: a real stick, and a disk slower than 5 MB/s, where the pause is longer, since a step is never under 1 MiB.
  - README, changes.md and the code say it, 0fd31ee75. The apps coordinator has the series. The branch's own run, with macOS and x86_64, is 51404924786.
- 2026-12-23T18:19Z checked: Measured at 5 and at 20 MB/s, on exFAT and on ext4, and on fast btrfs and ext4: the time against a plain copy, the longest time the count stands still, and when each count arrives
- 2026-12-23T18:19Z checked: On a disk that is writing at 5 MB/s or more, the count never stands still for more than about half a second, and the copy takes at most about 5% longer than a plain one
- 2026-12-23T18:19Z checked: Apps have the series of counts, to replay in the checks of the speed meter of Files
- 2026-12-23T18:19Z checked: README, changes.md and the checks say how the count moves on a slow disk
- 2026-12-23T18:22Z The apps coordinator replayed the series through the real speed meter and queue of Files (T962):
  - As main is today, on the stick at 5 MB/s: the speed read zero at all 31 frames from 2.1 to 5.1 s, while the copy went well.
  - With the new steps no series read zero while copying. The first speed came after 1.1 or 1.2 s.
  - A pause put in on purpose still reads zero after two seconds, as it should.
  - Still to come: the end of the branch's own run, 51404924786.
- 2026-12-23T18:46Z On tree D's base now, as the kit coordinator asked: kit/d-slow-steps at c966b2deb, one commit on kit/base-d2, three files; copy.rs is the tested one.
  - Run 51404924786 of the old branch, as far as it went: macOS green; arm64 file checks 89 of 89 on btrfs and on ext4, the package's 60 of 60.
  - Its unit part is red by one line that is not this task's: ci.github-runs, a test's clock, mended on the new base (T918). x86_64 probably does not start after that.
  - So the new branch's one hosted job runs on x86_64: gh-51410596549, with types, the file checks and the package's tests.
- 2026-12-23T18:52Z Hosted run 51404924786 of the old branch has ended: red by the one line of ci.github-runs, everything else on arm64 and macOS green, the four behavior parts included. As expected it had no x86_64 half. That is owed by the hosted job gh-51410596549 of the new branch, which is going.
- 2026-12-23T18:54Z Ready for tree D: kit/d-slow-steps at c966b2deb, sent to the kit coordinator. Its hosted job gh-51410596549 on x86_64 passed: types, the first compile on that base, file checks 89 of 89, the package's 60 of 60.
  - Not verified: the copy itself on a slow disk (the figures come from a script with the same rule), and a real stick.
  - exFAT and FAT were mounted for these checks on arm64 only; on x86_64 the joint tree's run does it.
- 2026-12-23T20:09Z done

## Result

On main in 4bead6ac7: on a disk that writes 5 MB/s the count stands still for 0.41 s at the longest, where it was 5.1; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
