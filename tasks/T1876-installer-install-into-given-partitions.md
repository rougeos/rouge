---
id: T1876
title: Installer: install into given partitions, also on a disk with 4096-byte sectors
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T09:04Z
parent: T1619
---

## Goal

The installer's engine installs into partitions it is given, on a disk that holds another system, and leaves the rest of that disk as it was.

The first user is a Mac that keeps macOS: its disk has 4096-byte sectors, which the engine refuses today.

It comes before the rest of T1619 because the Mac's first installation on its own disk waits for it (asked by mac-coordinator, 2026-12-27). Making room beside Windows stays in T1619.

## Done when

- [x] The engine takes the start-up partition and the root partition by their unique ids, checks what they are, and never writes the disk's partition table
- [x] A start-up partition that already holds files keeps them, and a second one on the disk is not touched
- [x] Disks with 4096-byte sectors work, whole and into given partitions
- [x] A test on a disk with 4096-byte sectors and another system's partitions: every byte outside the given partitions is the same afterwards, the system starts, and an update and a way back work
- [x] A power cut at each step leaves the other system whole and the given partitions recognized as unfinished

## Log

- 2026-12-27T00:48Z started
- 2026-12-27T00:50Z Settled by the coordinators: a disk with a second start-up partition is refused before anything is written, and bootc stays unpatched. The Mac's disk has only ours, with its early boot files already on it. The second one stays for the piece beside Windows (T1619).
- 2026-12-27T00:53Z Read the engine, bootc's and systemd's choice of partitions, and tried 4096-byte sectors on a file-backed loop device.
  - mkfs.vfat needs no option there: 4096-byte sectors, one a cluster, 261,599 clusters on 1 GiB, a valid FAT32.
  - The mark can be cleared together with the name that lets the system start, in one btrfs transaction (seen on the superblock's counter).
  - A design goes to the coordinator before the engine is changed.
- 2026-12-27T00:54Z The design is agreed; the engine is being changed.
  - Unfinished means: the label says so and there is no @os. The state between the two last writes counts as finished and is refused.
  - Our leftovers on the start-up partition are named in the question and removed after it.
  - The other partition types that the system would put to use by itself are refused, each with its reason in the page.
- 2026-12-27T00:57Z Committed: the table's script counts in the disk's own sectors (512 or 4096 bytes), with unit tests. Not run on a disk yet.
- 2026-12-27T00:58Z Committed: the chip check asks a hardware variant's own keeper before the TPM's, found by machine-secret's own rule. Tested with stand-in keepers only.
- 2026-12-27T01:12Z Committed: --into-esp, --into-root, --into-swap, with unit tests for every new decision.
  - Run on a file-backed disk with 4096-byte sectors that held another system, with the real bootc of a TEST image (aarch64): refused what it should, killed inside bootc and between the two last writes, installed after both. Every byte outside the given partitions was the same each time, and the other files on the start-up partition too.
  - Next: that disk started in an emulated machine, the page, then the test I15.
- 2026-12-27T01:14Z The installed disk (4096-byte sectors, another system's partitions around ours) starts in an emulated machine (aarch64, NVMe, TPM, no Secure Boot): sign-in after 95 s, machine area active, nothing failed. The other system's /home partition is not mounted, no partition is swapped to, the other files on the start-up partition are as they were.
  - I15 and the page are written, not run yet. Part IC took 1089 s in its last green run, 18 of the 20 minutes allowed, so I15 gets a part of its own (IG).
- 2026-12-27T01:24Z A whole file-backed disk installs with 4096-byte and with 512-byte sectors, and the given-partitions trial gives the same results on 512-byte sectors.
  - A root partition marked not to be used by itself was missed when sfdisk writes the mark with another one; fixed, with a test.
  - I15 is being run as written, in an emulated aarch64 machine, since the workflow can only run it once this branch is pushed.
- 2026-12-27T01:26Z checked: The engine takes the start-up partition and the root partition by their unique ids, checks what they are, and never writes the disk's partition table
- 2026-12-27T01:26Z checked: A start-up partition that already holds files keeps them, and a second one on the disk is not touched
- 2026-12-27T01:26Z checked: Disks with 4096-byte sectors work, whole and into given partitions
- 2026-12-27T02:23Z I15's first steps passed in an emulated machine: set up, the question, and a power cut inside bootc install (the machine killed) that left every byte outside the two given partitions as before.
  - A whole installation takes over 20 minutes emulated, so for the rest of the test's checks the installations are done beside the machine, by the same engine and bootc on the same disk. Each start waits until the memory of the computer it runs on is fine.
- 2026-12-27T03:06Z Done on the branch, for review: the engine, its unit tests, the page, and test I15 in a part of its own (IG), in signed commits, not pushed.
  - Every check of I15 has passed once, in two runs on emulated aarch64 machines without Secure Boot, not yet in the workflow: a disk with 4096-byte sectors beside another system's partitions, installed after a cut, started, updated, taken back, and every byte outside the two given partitions the same at the end.
  - Not shown: a cut at every step (it was cut inside bootc and between the two last writes), Secure Boot, x86_64, a real disk. The last two items stay open until the workflow has run it.
- 2026-12-27T03:11Z Read by the coordinator and accepted; two small changes follow, then main is merged and the workflow runs I15 (part IG) on this branch's own images.
  - Our folder on the start-up partition does not prove that nobody uses it: another system made with the same tools leaves the same one. The question now says so when the root partition does not hold an unfinished installation of ours.
- 2026-12-27T03:13Z Main merged and the branch pushed for its x86_64 images; then test I15 (part IG) is started by hand on them.
  - Four slow elements (bootc, the module, the compositor, xwayland-satellite) build anew here, since the branch stands on license texts that main does not have yet: about an hour instead of 14 minutes.
- 2026-12-27T03:20Z Both outside readers have read the installer's change. Their points, as judged by the coordinator, are one more round for the author; it does not merge before that and another look by the coordinator.
- 2026-12-27T03:39Z Review points repaired in the engine, its unit tests, I15 and install.md; committed on the work branch, not pushed yet.
  - Unit suites pass on macOS and Linux. The looks at given partitions and the first writes there were tried with the real tools on small file-backed disks, 512 and 4096-byte sectors.
  - Next: I15 on the images of run 52049081658, then the push and I15 again on its own images.
- 2026-12-27T03:44Z A power cut before every early command was tried on small file-backed disks (512 and 4096-byte sectors): the next run takes each state, and the start-up partition's other files are the same. Waiting for the TEST image of run 52049081658, then I15 on it.
- 2026-12-27T04:12Z The review round was read whole and accepted. A new wait for the TEST image of run 52049081658 is set, with an end after 90 minutes; then part IG on it.
- 2026-12-27T04:17Z Part IG is started by hand on the TEST image of run 52049081658: run 52055678115, with the test as pushed. The new cuts come with the next push.
- 2026-12-27T04:23Z The image run 52049081658 ended: both x86_64 image jobs passed; its red lint is the old check of the image policy, repaired since and merged here.
  - The review round is pushed (7a460e108): run 52056199774 builds its images. Part IG on the earlier image goes on (run 52055678115).
- 2026-12-27T04:33Z Part IG on the earlier image (run 52055678115) failed, by the test's own fault: at the start after the power cut the kernel had given the two NVMe disks each other's names, and the test went on with the old ones.
  - Read before that and good: the question, and the cut 8 s into the installation, with every byte outside the two partitions as before.
  - Not shown by it: the installation after the cut, the refusal of a finished one, the start from the given partitions.
  - The test now looks the names up at every start, and install.md says so to people. It goes again on the round's image.
- 2026-12-27T04:57Z The round's image run 52056199774 passed. Part IG runs on its TEST image with the repaired test: run 52059647869.
- 2026-12-27T05:20Z checked: A test on a disk with 4096-byte sectors and another system's partitions: every byte outside the given partitions is the same afterwards, the system starts, and an update and a way back work
- 2026-12-27T05:20Z Part IG passed on the round's image (run 52059647869), read whole: 22 minutes, 15 of them the test.
  - Cut 8 s into the installation, right after the root's mark is wiped, and while the start-up partition is cleared. After each cut, and after each of the two installations, every byte outside the two given partitions and every other file on the start-up partition is the same.
  - A finished system with the old label and another default subvolume is refused, and nothing is written.
  - It starts from the given partitions with Secure Boot on, updates and goes back; the rest of the disk is still the same. A whole disk with 4096-byte sectors installs too.
  - Not shown: a real disk or computer, a real second system, and a cut inside the seconds of one write to the start-up partition.
- 2026-12-27T05:21Z checked: A power cut at each step leaves the other system whole and the given partitions recognized as unfinished
- 2026-12-27T05:21Z Read by the coordinator in the raw results of run 52059647869 and accepted: all 13 steps of I15 are good.
  - Beside another system: every byte outside the two given partitions was as before after each of three power cuts, after two installations, an update and going back.
  - Item 5 is ticked on this: every early step cut in a simulation on both sector sizes, the long copy cut on the image, and the state between the last two writes made by hand.
  - Not shown: a real disk, real firmware, a real second system.
  - It goes to main with the tenth joint branch.
- 2026-12-27T05:24Z A disk without a table, with an empty one, or with other partitions now says that it does not hold the partitions asked for, and names the missing ids; only a table that cannot be read asks to check the disk's connection.
  - Unit test added; the three suites pass. The real reading was tried on small file-backed disks of both sector sizes.
  - Pushed (no run of its own; the next joint branch's full run has it).
- 2026-12-27T05:47Z The installer service's image test was red once on main (part IS of run 52053463787), and the image was not at fault.
  - All thirty checks passed; the line of one was cut in two by a line of the kernel's on the same console, so the test did not find it.
  - The test now takes the kernel's lines out before it reads. Tried on the saved console of the red run and of a green one: thirty of thirty in both. It is on this task's branch and lands with it.
- 2026-12-27T06:27Z It lands together with the ninth joint branch now, in one full run. Joining them needs work in the installer: the screen of a computer that cannot start, the setup's suggestions and the installation beside another system all write to the same start-up partition.
  - Its author joins them and extends the test (I15) by what each leaves there, also after a cut.
- 2026-12-27T06:28Z Next: this branch and the ninth joint branch are merged. The installer's screen for a computer that cannot start (T1540) and the answers for the first setup (T1757) write to the same start-up partition: what they write is taken into the rules for given partitions.
- 2026-12-27T06:37Z Merged with the ninth joint branch and main, not pushed: 0db93ddc3, for the tenth joint branch.
  - The screen of a computer that cannot start and its words are among our places on a given start-up partition, known by the program's own ID. They are written only once the root names that partition, and the words go before the system gets its name.
  - Checked: the unit suites on macOS and Linux, and a cut before each early command on small file-backed disks of both sector sizes, with the real program.
  - I15 has the new checks (two more cuts, our places after each, the firmware's list of what it starts). It has not run yet; the tenth joint branch's full run has it.
- 2026-12-27T06:44Z Joined with the ninth joint branch, read by the coordinator and merged into the tenth: beside another system the screen of a computer that cannot start is there too, and its words go before the installation is called finished. Its test I15 has five cuts now and runs with the tenth.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T08:24Z The full run of the tenth joint branch (52073455947) is red in one test, I1, and the fault is the test's: it counts everything named /run/rouge-install.* as a work folder left behind, and the lock of the one installation has such a name since this task's review points were repaired.
  - Both installs of that test went through. The test now counts folders only (3130f9b84); that one part runs again on the same images (52081010775).
- 2026-12-27T08:33Z The tenth joint branch: full run 52073455947 has ended. 351 results green, one red (I1), which is the test's own fault: it counted the new lock file of an installation as a left-over folder. Repaired in 3130f9b84.
  - My start of that part by hand cancelled four parts of the same run (IC, IG, IS, GF). All five run again on the same images: 52081250835.
  - The workflow's group now tells parts started by hand from a run's own (on the eleventh branch).
- 2026-12-27T08:56Z done
- 2026-12-27T09:04Z The installation beside another system (I15) did not run to its end in that run: the test's own machine did not start again after the first power cut. The harness took the killed TPM emulator's old socket for the new one's; a repair of one line is on the branch of T1759, and I15 runs a second time.
  - Another test's count is wrong since this task: I1 takes the installer's lock file in /run for a work folder left behind. Repaired in the same commit; nothing is left behind.

## Result

On main since 2026-12-27 (cea48e6ac). The installer takes given partitions beside another system, also with 4096-byte sectors; I15 green in 52081250835, with five power cuts. Not shown on a real disk or beside a real macOS: that is T1874's rehearsal.
