---
id: T2785
title: Swap files of our own on the main partition, encrypted, as macOS does it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2027-01-02T08:00Z
parent: T086
---

## Goal

Swap files on the main partition that are made as they are needed, encrypted by the part of Linux that writes memory out, with a key that exists only until the computer is turned off. Nothing is set aside on the disk, and a computer that gets more memory just makes more files.

The owner, 2026-12-30, on T2670: "Ok. Let's try to make it happen then, we can do it!!" and "Go for custom system implementation then, matching macOS. You can do some testing in VM of course."

A trial first, in virtual machines only. Hibernation is its other half (T2713).

## Done when

- [x] A design is written down: where the memory is encrypted, with which key, how files on the main partition grow and shrink, what happens when the disk is full, and how it works together with compressed memory, the memory guard and hibernation
- [x] A prototype runs in a virtual machine with 4 KiB and with 16 KiB pages: swap files on the main partition, and nothing readable in them on the disk
- [ ] It never stands still or loses data with memory and disk both full, and with files being added and removed under load
- [ ] Compared with the partition: speed, and how many apps fit (with T2780's way of measuring)
- [ ] The size of the change to Linux is counted, and both outside readers have read it

## Log

- 2026-12-30T11:27Z started
- 2026-12-30T11:27Z Design first: reading Linux's swap code and the file system's side of swap files. Small experiments later.
- 2026-12-30T13:42Z A first try of encrypted swap in a virtual machine: nothing readable on the disk, but two runs read back wrong data. A comparison without encryption runs now, to find the cause.
- 2026-12-30T14:13Z Design written. A throwaway version in virtual machines, 4 and 16 KiB pages: swap files on the main partition, encrypted by Linux, nothing readable on the disk. Speed, a full disk and real hardware are not tried yet.
- 2026-12-30T14:13Z To the entry about wrong data: it showed without our change too, so it is not from the encryption. With other emulated processors everything read back right.
- 2026-12-30T14:13Z checked: A design is written down: where the memory is encrypted, with which key, how files on the main partition grow and shrink, what happens when the disk is full, and how it works together with compressed memory, the memory guard and hibernation
- 2026-12-30T14:13Z Design read and accepted by the coordinator. Swap files on the main partition, encrypted by Linux on their way to the disk with a key that is never stored; compressed memory stays in front; a small service makes and removes the files.
  - A throwaway version ran in virtual machines with 4 and 16 KiB pages: every page came back right, and none of the programs' memory could be read on the disk.
  - What macOS has and Linux 7.4 does not: writing the blocks compressed. So about two to three times as much is written for the same memory.
  - Next: a real prototype of the encryption with the tests that would show it wrong, then the measurement (T2780), then both outside readers.
- 2026-12-30T14:14Z started
- 2026-12-30T20:40Z Prototype of stage 1: a kernel patch for encrypting swap areas and its trial are committed on the work branch, not wired into the image.
- 2026-12-30T20:40Z Virtual machine trials pass with 4 and 16 KiB pages; one short emulated round on x86_64. Not tried on real hardware.
- 2026-12-30T20:54Z The first prototype works in virtual machines: with it on, nothing readable reached the disk and no data was wrong, also when memory or the disk ran out, under faults and after a power cut.
  - Reading single pages back is slower than it should be. The likely cause is a wait and not the encryption itself; that is measured next, before the two outside readings.
- 2026-12-30T21:19Z Measuring where the read-back time goes: the trial build waits its turn on the shared build machine.
- 2026-12-31T00:44Z Swap read-back: the lost time was mostly two wake-ups between processors; decrypting single-page reads where they complete brings a virtual machine's page-at-a-time rate close to clear. Committed on the work branch; a prompt for the outside readers is ready.
- 2026-12-31T00:45Z Coordinator: the encrypted swap reads back nearly as fast as one in clear, in a virtual machine with 16 KiB pages: single pages 278 against 303 MiB/s in order (155 before the repair), and level when scattered. Large reads in order are still slower, 989 against 1516.
  - Most of the time had gone into waking a second processor, not into the encryption.
  - Both outside readings have begun. Not known yet: how much of it holds on a real M1, which is measured there.
- 2026-12-31T00:54Z Coordinator: both outside readings are in and judged. Neither found a way for readable pages to reach the disk. The review points are being repaired, and the fault tests are repeated on the final version.
- 2026-12-31T01:51Z review points repaired
- 2026-12-31T01:52Z Coordinator: the review points are repaired, and the fault tests hold on the final version with pages of 4 and 16 KiB. No readable page was found on the disk in the test that looks for one.
  - One point of a reader, which I had accepted, was not a fault. A trial shows that the kernel already keeps that case apart.
  - A correction to the entry of 00:5xZ on speed: this time the middle values did not confirm the gain for single pages. The build machine was busy, and the values jump by a factor of ten. The best runs are near the earlier figures. What it is worth is measured on a quiet computer, and on the first Mac.
  - The difference goes to both outside readers now.
- 2026-12-31T01:57Z Coordinator: both outside readers have read the difference. A correction to my last entry: the point I had withdrawn is a real one, reached in another order than the one that was tried. It is being repaired, with a test for that order, and is read again.
- 2026-12-31T02:23Z Coordinator: the point of both readers is confirmed and repaired. The order they described makes the earlier version fail, and the repaired one holds. The fault tests ran again with pages of 4 and 16 KiB, without a failure. One more guard is added before the readers see it again, since our service will add and remove swap files while the computer runs.
- 2026-12-31T02:37Z Coordinator: the further guard is in, with a test that fails without it. Both outside readers have the result for a third reading.
- 2026-12-31T02:46Z Coordinator: neither outside reader could break the repaired path. They name further places with the same cause. Since this is the third round about it, the cause itself is to be removed: swapoff waits once more before it lets go of an area, and the single guards go out again. The agent first tries to refute that.
- 2026-12-31T03:03Z Coordinator: the cause itself is gone: swapoff waits once more before it lets go of an area, which takes about 13 ms. The single guards are out again. One further fault of ours came up on the way and is repaired. The fault tests hold with pages of 4 and 16 KiB. Both outside readers have this one idea for a last look, and the speed is measured again while the machine is quiet.
- 2026-12-31T03:10Z Coordinator: the outside reading is finished. In four rounds the readers found two faults of weight, both repaired at their cause. In the last one the second reader found no way for a page to reach a wrong area or the disk in clear; the first reader declined that part. One line for ARM processors is added, then comes the service that makes and removes the swap files.
- 2026-12-31T03:37Z Coordinator: the speed is measured properly now, with every variant in one boot, in a virtual machine with 16 KiB pages.
  - With one disk queue the extra change for faster single reads gives 10 to 12 % with one reader and nothing with eight. With processors that never sleep it even costs 8 % there.
  - So it comes out, and the change to Linux gets smaller. With several queues, as in a PC's SSD, it gave about 45 %; it is kept aside and can come back after a measurement on real hardware.
  - Encrypted against clear, without it: single pages 380 against 474 MiB/s with one reader; large reads in order 1.8 against 3.1 GB/s.
  - Next: the service that makes and removes the swap files.
- 2026-12-31T03:44Z Coordinator: the change to Linux is in its final form for this stage, about 260 lines in 6 files. The five main tests hold on it, with nothing readable on the disk.
  - Still to repeat on this last version: a full disk, memory that runs out, faults of the disk and a power cut. They held on the versions before it.
  - x86_64 has to be built again, and no real computer has run it.
  - The next piece is the service, by a new agent, which begins with those repeats.
- 2026-12-31T04:29Z Repeating the remaining tests on the final kernel change. The trial's source matches the pinned Linux plus the committed patch exactly; fresh kernels are being built.
- 2026-12-31T04:31Z Writing the service that makes and removes the swap files, on a branch of its own; nothing of it is switched on in an image.
- 2026-12-31T04:47Z The service is written; its rules have tests, and on a real btrfs the files, the disk floor and the refusal without the switch hold. Now trying it with real swap in a small virtual machine.
- 2026-12-31T04:58Z The swap file service is committed on its branch, in no image. Its tests hold, and in a small virtual machine it made, kept and removed real swap files. As accounts hold nearly the whole disk, it would not yet find room on an installed computer.
- 2026-12-31T05:00Z Coordinator: the first piece of the service that makes and removes the swap files is written and read. It is in no image, and it adds nothing on a Linux that does not encrypt swap.
  - Its rules hold in tests, and on a real file system in a virtual machine. It has not run together with the encrypting Linux yet, nor on a real computer.
  - An installed computer has no room for such files today: people's folders take nearly the whole disk from the start. How swap gets its room is being designed now.
  - Also in work: what happens to the files at a restart and a shut-down.
- 2026-12-31T05:04Z On the final version, in virtual machines with 4 and 16 KiB pages: allocation faults, full disk with full memory, disk faults, snapshot and resize, power cut, adding and removing files all held. x86_64 and the walk through start-up allocation failures still running.
- 2026-12-31T05:07Z A design for where swap files get their room is written: the account service keeps a little room free for them and takes it back from open folders as it does today. Figures and questions are with the coordinator. No product code; only timing trials in the build machine.
- 2026-12-31T05:10Z Coordinator: the design for the room on the disk is read and accepted. The account service keeps a small part free and refills it from the open folders by itself; the swap files take only from that. Room that is empty comes back in hundredths of a second in a virtual machine, 4 GiB with files in it in 8 to 19 seconds. How much may be taken is asked in T2865.
- 2026-12-31T05:34Z x86_64 build of the final version, emulated: reading swapped memory back and allocation faults held. The long walk through start-up allocation failures goes on, one virtual machine at a time.
- 2026-12-31T07:05Z x86_64 emulated: the file add-and-remove run ends some of its own programs when its memory limit is reached. The same happens with encryption off; a run on a kernel without the change is being made to confirm it is the test's own limit under emulation.
- 2026-12-31T07:17Z Repeating the x86_64 file add-and-remove run, with and without the change in turn, to settle why it ends some of its own programs.
- 2026-12-31T07:23Z Swap service follow-up done, local only.
  - Shutdown after a restart of the service now switches the areas off and closes the file system (before: swapoff failed there). With or without areas of the first start, shutdown took 3.3 to 3.5 s in the trial machine.
- 2026-12-31T07:23Z Swap service: read by the coordinator at its last state. The areas now keep their full names after the service restarts, so that a shutdown switches them off and closes their disk; compared with the state before, on one machine each.
  - It waits for the answer on how much of the disk the files may take (T2865), then for both outside readings.
- 2026-12-31T07:57Z Settled: in the emulated x86_64 run the programs were ended by their own memory limit before the first swap file was on; the kernel without the change does the same. The test now waits for the first files, and is being run again.
- 2026-12-31T08:20Z All repeats on the final version held: 4 and 16 KiB pages and, emulated, x86_64. Three checks of the trial itself could not fail or raced, and are repaired on the work branch. Not tried on real hardware.
- 2026-12-31T08:20Z checked: A prototype runs in a virtual machine with 4 KiB and with 16 KiB pages: swap files on the main partition, and nothing readable in them on the disk
- 2026-12-31T08:20Z Coordinator: the repeats are read. The change to Linux holds in every trial asked for, on virtual machines with 4 and 16 KiB pages.
  - Among them: memory and disk full together, disk errors, a power cut, every step of switching on and off made to fail once, and files added and removed under load. No data was lost and nothing readable was found in swap on the disk.
  - The point on standing still stays open until the real service passes the same trials.
  - Next: the answer on the share of the disk (T2865), then both outside readings of the service.
- 2027-01-01T21:27Z The owner answered T2865 (D583): at most twice the memory and a quarter of the disk, a small part kept ready, nothing more below 10 GB free. Next is the account service's part: it keeps that room and takes it back from open folders.
- 2027-01-01T21:32Z Room for swap files, account service: started on base/swap-room. The kept-ready part, the figure for the swap service and the report lines are written; tests next.
- 2027-01-01T23:27Z Account service's half of the room for swap files is committed on base/swap-room (not pushed): the kept-ready part, the figure for the swap service and the report lines. Unit tests, a trial on a real btrfs with encrypted folders and the existing space tests pass in the build machine. With swap unencrypted, as on every image today, the plans are the same as before. Leftover files of a later image are not built yet.
- 2027-01-02T00:18Z Room for swap files: the kept-ready part now gives way to a folder that runs out, and does not go to and fro. Committed on base/swap-room, not pushed. Trials on a real btrfs pass; in the full run two timing tests failed under load and passed three times each alone.
- 2027-01-02T00:31Z Two outside readings of the account service's part are in. They agree that it has too many moving parts: the plan that shares the disk among people got a new rule, and most points come from that. Before anything is repaired, a simpler form is weighed: one swap file always prepared, its room taken as an update takes its own. So this is not in image 46.
- 2027-01-02T00:32Z Both outside readings of the account service's half are in. A simpler form, without a new rule in the planner, is written up for the coordinator; no code changed.
- 2027-01-02T00:33Z The simpler form is chosen: the swap service makes one file of 1 GB at a time, only when the account service says so, and takes unused files away when the person with the least room comes to 10 GB. The plan that shares the disk among people stays as it is today. About a fifth of the code of before. D583 stands as the owner chose it.
- 2027-01-02T00:50Z The account service's figure for swap files is built on a local branch. In a trial on real btrfs the reserve stays slightly short after one file, so no second file would be allowed; the choice of remedy is with the coordinator.
- 2027-01-02T01:00Z The simpler form is built, and its first measurement found a fault in the rule itself: after one file the reserve stayed a few MB short, and no second file was allowed.
  - Repaired in the rule: what is short is taken back from the folders' free room, only while everybody has more than 10 GB left, and never for less than 64 MB.
  - The trials on a real disk follow after that.
- 2027-01-02T01:41Z The account service's half of room for swap files passes its new trials on real btrfs; the whole root test set is waiting in the build queue.
- 2027-01-02T02:36Z The account service's half of room for swap files is ready to be read: its trials and the root tests pass on real btrfs, but for one known timing test that passes alone.
- 2027-01-02T02:39Z The part that finds room on the disk is built anew in a simpler form, and read by the coordinator. It goes to the two outside readers now.
  - Swap may borrow one file of 1 GiB from the room that is kept free, and it is taken back from people's folders only while the one with the least still has more than 10 GB.
  - Tried on a real disk layout with one, two and three people: nothing moves at rest, and the room came back after each file.
- 2027-01-02T02:47Z Read from outside by two readers. Both found one real fault: with little room to spare, a swap file could be made and removed by turns. The rule is changed so that this cannot happen, and it becomes simpler: the swap service looks at the free room itself just before it makes a file. Nothing of this is in an image yet.
- 2027-01-02T02:48Z Both outside readings checked against the code. The simpler rule leaves one gap, put to the coordinator before the repairs are built.
- 2027-01-02T03:36Z Review points repaired: the account service's side of room for swap files is simpler, and no swap file is made and removed by turns near the line. Ready for the coordinator to read the difference.
- 2027-01-02T03:36Z The part that finds room on the disk is done: repaired after the outside readings and read again by the coordinator.
  - Next, the three pieces come together: the encryption, the service that makes the files, and the room on the disk. Then the whole is tried in a virtual machine, with memory and disk both full.
- 2027-01-02T03:37Z Joining the three pieces (encryption, swap service, room on the disk) on one branch, then trying them together.
- 2027-01-02T04:01Z Swap service now follows the account service's figure and no longer judges room itself; its 25 tests pass on a real file system. Building the trial's virtual machine next.
- 2027-01-02T04:16Z Whole chain runs in a virtual machine with the real services. An update's request gets the room, also while a file is being made. Now the long trials with pages of 4 and 16 KiB.
- 2027-01-02T04:31Z Trials: both services ended at each step and at random moments leave no swap file over and no folder lost (pages of 4 KiB). The long trials continue, one virtual machine at a time.
- 2027-01-02T05:01Z Trials: an update's request, ending both services at each step and power cuts all held (4 KiB); two people with memory full held (16 KiB). The 30 minutes with memory and disk full are running.
- 2027-01-02T05:36Z The 30-minute run ended early twice because of a fault in my test harness, now repaired; it is running again.
- 2027-01-02T06:01Z 30 minutes with memory and disk full (4 KiB): no wrong page or file; a small write into a person's folder took up to 7 s once and otherwise about 3 s at most. The same with 16 KiB pages is running.
- 2027-01-02T06:32Z The same 30 minutes with 16 KiB pages: passed, no wrong data, longest small write about 3 s. The other trials are rerunning on the final image.
- 2027-01-02T07:43Z All trials of the joined swap files passed, with pages of 4 and of 16 KiB; the marker check was shown able to fail. The change that lets files go one after the other after ten calm minutes is tried by unit tests only. Nothing is switched on, and it is not tried on a real computer.
- 2027-01-02T07:44Z The swap files are joined and tried as a whole in a virtual machine, with small and large memory pages: 30 minutes with memory and disk full, an update asking for room, each service ended at every step, and a power cut. All passed. It is off in every image.
  - Left before it may be turned on:
  - one early power-cut run found two traces of the test text on the disk that are not explained; later runs found none. The cut is repeated many times until that is understood.
  - seven small points of the first outside reading are to be repaired; the second reading runs.
  - a real computer and x86_64.
- 2027-01-02T07:50Z Repairing the review points in the swap service (local branch)
- 2027-01-02T07:59Z Review points repaired (local commit); unit tests and tests on btrfs pass. Repeated cut trial prepared, not started.
- 2027-01-02T08:00Z Review points repaired, read by the coordinator. Next: the power cut repeated 40 times in the virtual machine, as soon as that is free.
