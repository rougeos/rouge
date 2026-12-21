---
id: T270
title: Updates: a power cut just after staging blocks every later update
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T13:03Z
---

## Goal

A power cut within seconds of an update being staged must not leave a machine unable to update.

Measured twice in a VM by the T261 agent on 2026-12-21 (bootc 1.17.6, composefs backend, main's image):

after 'bootc switch' returned 0 and the power was cut, the next start shows loader/entries.staged/ on the EFI partition holding a 0-byte entry file

and a temporary file beside it (the entry was renamed into place without being synced first, the same torn rename measured for our own boot pieces), and from then on 'bootc status', 'bootc switch' and 'bootc rollback' all fail with 'Parsing bls config:

Missing version value'.

The machine still starts its current image; updates and rollbacks are blocked until someone removes that folder by hand. Nothing of ours writes there.

Fix on our side:
- at each start, before anything can stage an update, when nothing is staged (no /run/composefs/staged-deployment), remove a leftover loader/entries.staged;
- it is always an orphan then, since what was staged at a clean shutdown has been swapped in, and bootc itself has forgotten the rest.

## Choice

The updater we build on (bootc) can leave a machine unable to start if power is lost at the wrong moment. We have a fix and are landing it in our image. The question is whether to report it to bootc's project.

What we measured, on both architectures, 10 power cuts a row:

- After "go back to the previous version": every cut in the next 45 seconds left the machine unable to start. The window is one to two and a half minutes.
- At an ordinary update's restart: a cut within about a third of a second of the updater's last step left it unable to start, 10 of 10. That is rare for one machine, not rare across many machines over time.
- After an update is staged: the machine starts, but the updater then fails until a leftover folder is removed.

The cause: the boot partition's format (FAT) writes a renamed file to the disk late, and the updater does not ask for it to be written before its next step.

The fix: 23 lines that ask for the write at four points. With it, every row above is 10 of 10 fine, in about 100 cuts. It costs a few milliseconds.

A machine already stranded cannot repair itself; it needs a person with a USB stick. The fix prevents it.

Reporting it would let the fix live in bootc and not in a patch we carry, and other systems that use bootc this way have the same fault. It would be a public issue on bootc's GitHub project, with our measurements and the patch, from the account our agents use. It names nothing private.

May it be reported?

1. Yes: you file the issue with the patch, and show me the text first
2. Yes: you file it without showing me first
3. I will file it myself; prepare the text
4. Not now

Lean: 1

## Answer

- 2026-12-21T11:55Z option 4: Not now; But let's keep a running list of patches that we should upstream, with this one in it.

## Done when

- [x] A test: stage an update, cut the power within seconds, start: bootc status works, a new update stages and starts, a rollback works (seen failing without the fix)
- [ ] The tidy step is its own small script and unit, ordered before anything that stages;
  - it removes only loader/entries.staged and its temporary files, only when nothing is staged, follows no link, and says what it removed
- [x] Both outside readings, with the boot-pieces tool
- [x] The owner is asked whether to raise the missing sync with bootc's project

## Log

- 2026-12-21T01:59Z started
- 2026-12-21T01:59Z Started (delegated from the OS coordinator, on branch base/esp-pieces as its own commit): read bootc 1.17.6's writers of loader/entries.staged, then a test seen failing (stage, cut, start: status, a new update, a rollback), then a small script and unit that remove a stale entries.staged at start
- 2026-12-21T01:59Z Coordinator: found by the T261 agent while testing its own tool;
  - given to that agent as its own commit, script and unit on base/esp-pieces (its test needs it), to go to both outside readers with the boot-pieces tool.
  - Placed in the plan under delivery (row 6): it breaks updates on a machine, so it does not wait
- 2026-12-21T02:17Z Test written first (os/tests/esp-pieces.py, U: stage, power cut within seconds, start; then bootc status, a new update, a rollback) and seen failing on images without the cleaner:
  - U1-U3 FAIL, bootc status 'Missing version value'. bootc's writers of loader/entries.staged read in 1.17.6's source (staging, finalize, rollback, delete, update, the renaming of older UKIs);
  - the cleaner (os/files/bootc/rouge-staged-entries, its unit ordered before every bootc unit at start, and 5 unit tests) written; images with it being built
- 2026-12-21T02:29Z Second finding, reported to the coordinator:
  - a power cut about 2 s after 'bootc rollback' left my VM unable to start (edk2 fell to its boot menu):
  - fsck.fat -n on a copy of its EFI partition says '/loader/entries Contains a free cluster', i.e. the exchange of entries and entries.staged had not reached the disk but the removal of the old folder had.
  - Measured once, aarch64 VM. Not covered by the cleaner (the machine never reaches Linux)
- 2026-12-21T02:29Z Coordinator: WIDENED and moved first.
  - The same agent cut the power about two seconds after 'bootc rollback' returned, and its VM did not start again: the firmware failed to start the loader and fell to its own menu;
  - the EFI partition's loader/entries named a chain of freed clusters (read-only check of a copy). Once, aarch64, not repeated yet.
  - Its reading, not verified: bootc exchanges the entries folder with the staged one by a rename and then removes the old one; on FAT the rename reaches the disk late and the freeing of clusters at once.
  - The shutdown step of every update does the same exchange. So this task is now: the updater's writes to the EFI partition against a power cut, on both architectures.
  - Asked for, in order: a table of cuts after switch, after rollback, at the finalizing shutdown and at first start, on x86_64 too; where bootc mounts the partition;
  - the same cuts with the partition synchronous, and what that costs at staging; then a proposal (a synchronous partition for every writer, a change to bootc, which is our own element, or both).
  - T261's stages 2 and 3 wait behind it: a boot that breaks comes before a new brick
- 2026-12-21T02:31Z Widened by the coordinator: the updater's writes to the EFI partition are not safe against a power cut; T270 now comes first.
  - Plan: cut matrix (a) after bootc switch returns, (b) after bootc rollback returns, (c) during and just after the finalizing shutdown, (d) during a first start;
  - 10 cuts each, aarch64 here and x86_64 under OVMF in CI (no x86 KVM on this Mac), on images that do not carry our units.
  - Read so far: bootc's own ESP mount (boot.rs 436-488, mount_esp_writable) remounts any existing mount of the partition with NOEXEC|NOSUID and no sync, so a mount option of ours is cleared by bootc's first write
- 2026-12-21T02:34Z Confirmed by trial (my VM, bootc 1.17.6): after 'mount -o remount,sync /boot' the superblock shows 'rw,sync,...';
  - after one 'bootc rollback' it shows 'rw,fmask=...' without sync. bootc's mount_esp_writable (boot.rs 482-488) remounts the existing mount with NOEXEC|NOSUID, and the remount resets the shared superblock's flags.
  - So no mount option of ours can make bootc's writes synchronous.
  - Drafted the bootc change (os/files/bootc/patches/0002: syncfs after the staged entries are written, and before and after the exchange of entries and entries.staged, before the old folder is removed; 11 lines in two files);
  - building the element in OrbStack now. Cut harness os/tests/bootc-cuts.py written (cases a-d)
- 2026-12-21T02:34Z Fault in my own start-time cleaner unit (uncommitted, never pushed): it was ordered Before=bootc-sysusers-shadow-sync, which runs before systemd-sysusers and so before local-fs.target;
  - with the cleaner After=local-fs.target that made an ordering cycle, and systemd skipped the ESP automount and the @homes/@machine mounts (seen in my VM's serial log).
  - Fixed: ordered only before bootc-fetch-apply-updates.service. A VM test of the cleaner must check the start log for 'Ordering cycle'; added to my list
- 2026-12-21T02:35Z Cut matrix harness ready (os/tests/bootc-cuts.py, in my worktree: cases a/b/c/d, windows 0-5 s after switch, 0-5 s after rollback, 0-4 s after systemd stops the finalize unit, 2-40 s after QEMU starts a fresh install).
  - Building plain aarch64 trial images (no tool, no units: today's behaviour) and the patched bootc element in OrbStack.
  - Asked the coordinator whether I may push one commit and dispatch a cuts workflow twice for the x86_64 table (no x86 KVM on this Mac)
- 2026-12-21T02:35Z Coordinator: the x86_64 table comes from GitHub Actions (the Mac has no x86_64 virtualization fast enough): approved as a trial branch of its own, base/bootc-cuts, with a workflow triggered only by a push to it, a matrix over bootc as-is and patched;
  - not merged. The draft change to bootc is 11 lines in two files (a sync of the partition after the staged entries are written, and before and after the exchange of the entries folders, before the old one is removed)
- 2026-12-21T03:03Z aarch64 cut table started (plain images, bootc 1.17.6 as in the image, seed 7001, 10 cuts per case).
  - First row: b1, a cut 0.59 s after 'bootc rollback' returned: the machine does not start (firmware boot menu). Reproduced the stranding of earlier.
  - Patched bootc element building locally: the freedesktop-sdk public cache lacked some of its dependencies for aarch64 (skopeo, btrfs-progs, sphinx and private python elements were built from source, about 13 min), bootc's own compile started 02:47 UTC
- 2026-12-21T03:16Z Pushed trial branch base/bootc-cuts (d5c1cd54, never to be merged): cuts.yml, push-only, runs os/tests/bootc-cuts.py on x86_64 KVM against main's newest green image, matrix bootc as-is/patched x cases a,b,c,d,r (r = control: ordinary restart within 2 s of rollback, no cut), 10 each;
  - the patched bootc is our element built in the job from the public cache plus patch 0002, its version, sha and the element's diff against main in the artifact.
  - Run 50719866113. Locally: patched aarch64 element built in 36 min (deps the public cache lacked 13 min, bootc 22 min); its binary carries the new syncfs contexts;
  - sanity: 2 control rows with it, both started. aarch64 as-is table restarted with the fixed harness (seed 7002, cases b r a c d);
  - the first try's 3 rows: b1 0.59 s, b2 1.6 s, b3 3.29 s after rollback, none started.
  - Also answered the coordinator on run 50711155166 U3: a harness fault (rc=0 anchored regex broken by the shell's OSC prompt sequence), no restart happened
- 2026-12-21T03:26Z aarch64, bootc as in the image, case b (cut 0.3-4.5 s after 'bootc rollback' returned): 10 of 10 do not start (firmware boot menu or shell).
  - Read in bootc 1.17.6: every writing command opens the ESP through mount_esp_writable (store/mod.rs 627-628, cli.rs 1303), which remounts /boot without sync and mounts the partition again;
  - its TempMount is dropped with a lazy unmount and no sync (mount/src/tempmount.rs 197-203), and /boot stays mounted, so nothing is flushed when bootc returns;
  - the fsync of loader/ at rollback.rs 84 writes the FAT (the old entries' clusters freed) but not the exchanged entries, which reach the disk only with the inodes' writeback.
  - One more site of the same pattern, not patched in the trial: finalize.rs 175-187, the exchange of the staged global UKI add-ons (only when add-ons are staged; we have none)
- 2026-12-21T03:48Z aarch64 table, bootc as in the image (seed 7002): b (cut 0-5 s after rollback returned) 10 cuts, 10 do not start; r (control, ordinary restart within 2 s of rollback) 10, all start and bootc works;
  - a (cut 0-5 s after switch returned) 9 cuts, all start, bootc status fails in 9 of 9 until entries.staged is removed by hand (one later switch failed too; fsck reclaims the 110 MB staged UKI each time);
  - c (finalizing restart, cut 0.8-3 s after the finalize unit began to stop) 5 valid cuts, all start on the new image, all fine (harness fault: the other 5 tried to switch back to the rollback image, which bootc refuses; fixed, c to run again with a 0-1.5 s window);
  - d (first start, cut 4-34 s) 10, all fine. Patched table running now
- 2026-12-21T04:17Z Case c redone with the cut from inside the guest (the host console lags too much to time it): a drop-in replaces the finalize unit's stop command by bootc's finalize in the background and, 0-2 s after it began, sysrq b (an immediate reset, no sync, no unmount).
  - As-is aarch64, first 3 rows: finalize already finished at the cut (0.23-1.64 s), and the machine does NOT start (firmware menu).
  - So an ordinary update's finalizing restart strands the machine if power is lost in the seconds after bootc's finalize, before the shutdown unmounts /boot.
  - The earlier host-timed c rows all started because the cut landed after the unmount. aarch64 patched table done (b, a, r, d): every row started, bootc worked in all; patched c running
- 2026-12-21T04:26Z aarch64, bootc as in the image, case c from inside (reset 0.15-1.9 s after the finalize began, /boot mounted):
  - 10 cuts;
  - 9 came after the finalize had finished and in all 9 the machine does not start;
  - 1 came during it and the machine started on the old image.
  - Running next: case b with /boot unmounted before the rollback (bootc's own mount then ends with bootc), to see whether the window depends on the automount
- 2026-12-21T04:29Z aarch64 table as it stands (10 cuts per row, /boot mounted before each operation).
  - As in the image:
  - a (0-5 s after switch) 9 valid cuts, all start, bootc status fails 9/9 until entries.staged removed;
  - b (0-5 s after rollback) 10/10 do not start;
  - c (reset 0.1-2 s after the finalize began, from inside) 9 after the finalize ended: 9/9 do not start, 1 during it: starts on the old image;
  - r (control, plain restart after rollback) 10/10 fine;
  - d (first start) 10/10 fine.
  - Patched (0002, three syncfs): a 10/10 fine; b 10/10 start on the rollback target; c 10/10 start (9 on the new image, 1 during: old image); r 10/10; d 10/10.
  - Coordinator: add the fourth site (finalize.rs, staged global UKI add-ons) as a separate hunk; land later on a clean branch base/bootc-sync from main after the install command's merge, with a permanent test
- 2026-12-21T04:31Z Safety net tried on a copy of the stranded aarch64 disk (loader/entries unreadable, I/O error):
  - with one UKI copied to the top of EFI/Linux (a Type 2 entry),
  - systemd-boot found it and the machine started to a login on that image (composefs.digest of A). bootc then fails on the unreadable entries (Getting sorted Type1 boot entries: Input/output error),
  - so a repair step would still be needed,
  - but no person.
  - Without that file nothing on the partition can start the machine (systemd-boot does not look in EFI/Linux/bootc/). Patch v2 (with the add-ons hunk) drafted: 20 lines in three files
- 2026-12-21T04:48Z x86_64 round one (run 50719866113, OVMF+KVM, 10 cuts per row unless said): as-is a:
  - all start, bootc status fails 10/10;
  - as-is b: 8/8 do NOT start (systemd-boot finds only 'Reboot Into Firmware Interface' and goes to the firmware's UiApp; job hit its 60 min limit before rows 9-10);
  - as-is r 10/10 fine;
  - as-is d 10/10 fine;
  - patched a 10/10 fine, b 10/10 start on the rollback target, r and d 10/10 fine;
  - c rows of that run superseded (host-timed cut). aarch64 more: b with /boot unmounted before the rollback 10/10 start (bootc's own mount is then the last and its end flushes);
  - ordinary update restarts: /boot is held mounted by bootc-finalize-staged-hold whenever an update is staged, automount idle timeout 2 min;
  - finalize end to /boot unmount 0.065-0.170 s so far.
  - Round two pushed (1a113836): c from inside as-is and patched, c with /boot unmounted, s timed, a and b with /boot unmounted, a and b at fixed delays 5/15/30/45 s
- 2026-12-21T05:07Z Windows measured on aarch64 (bootc as built): after 'bootc rollback' with /boot mounted, cuts at 5, 15, 30 and 45 s (two each) all leave a machine that does not start (8/8); the partition's written-sector count after the rollback returns moves at 27 s (+1), 63 s (+4) and 158 s (+1): the window is about one to two and a half minutes, not seconds. With /boot unmounted before the rollback (bootc's own mount the only one), 10/10 start. Ordinary update restart (10 timed): finalize 0.19-0.24 s, finalize end to /boot unmounted 0.050-0.072 s (median 0.065), finalize end to reset 0.31-0.38 s; so at shutdown the exposed span is under about 0.6 s per update; case c shows what a cut in it does (9/9 stranded), not how likely. /boot is held mounted by bootc-finalize-staged-hold whenever an update is staged; automount idle timeout 2 min otherwise
- 2026-12-21T05:16Z x86_64 round two (run 50730660452, all 8 jobs green): as built, c inside cut 10/10 do not start (/boot mounted) and 10/10 with /boot unmounted before (the hold unit remounts it); patched c 10/10 start (8 on the new image, 2 cut during finalize on the old one), bootc works; b at 5/15/30/45 s 8/8 do not start; b with /boot unmounted 10/10 start; a with /boot unmounted status fails 10/10; a at fixed delays status fails 6/8. Ordinary restart on x86: finalize end to /boot unmounted 0.055/0.073/0.082 s, to reset 0.210/0.257/0.270 s (min/median/max, n=10). Cost (aarch64): switch 4.4-7.2 s as built vs 4.5-6.6 s patched, rollback 0.07-0.16 vs 0.04-0.23 s; a sync of the partition right after either takes 1-22 ms. Patch v2 has the fourth hunk (staged global UKI add-ons, comment says not exercised: we stage no add-ons); not compiled yet. Proposal written (kept in the build folder, sent to the coordinator).
- 2026-12-21T05:17Z asked: The updater we build on (bootc) can leave a machine unable to start if power is lost at the wrong moment. We have a fix and are landing it in our image. The question is whether to report it to bootc's project. What we measured, on both architectures, 10 power cuts a row: - After "go back to the previous version": every cut in the next 45 seconds left the machine unable to start. The window is one to two and a half minutes. - At an ordinary update's restart: a cut within about a third of a second of the updater's last step left it unable to start, 10 of 10. That is rare for one machine, not rare across many machines over time. - After an update is staged: the machine starts, but the updater then fails until a leftover folder is removed. The cause: the boot partition's format (FAT) writes a renamed file to the disk late, and the updater does not ask for it to be written before its next step. The fix: 23 lines that ask for the write at four points. With it, every row above is 10 of 10 fine, in about 100 cuts. It costs a few milliseconds. A machine already stranded cannot repair itself; it needs a person with a USB stick. The fix prevents it. Reporting it would let the fix live in bootc and not in a patch we carry, and other systems that use bootc this way have the same fault. It would be a public issue on bootc's GitHub project, with our measurements and the patch, from the account our agents use. It names nothing private. May it be reported? (1: Yes: you file the issue with the patch, and show me the text first; 2: Yes: you file it without showing me first; 3: I will file it myself; prepare the text; 4: Not now)
- 2026-12-21T05:17Z Coordinator: the proposal is read and accepted. Chosen: the patch (four places where the partition is synced, 23 lines), the start-time cleaner for leftovers, and a permanent power-cut test in the updates workflow (x86_64, about 20 minutes beside the other jobs), on base/bootc-sync; a general check for ordering cycles in the start log goes with it, because the cleaner's first unit made one that silently dropped mounts
  - not built: a fallback boot entry that could start a stranded disk. It is a design of its own (which image it holds, keeping it in step, its order against the real entries). So a disk already stranded needs a person; the patch prevents the state
  - what is left with the patch, believed and not proven: a sector torn during the exchange, or a disk that reorders writes across a flush; none of about 100 patched cuts showed it
  - both outside readers read the patch and the cleaner before the merge
  - the owner is asked whether it is reported to bootc's project
- 2026-12-21T05:24Z base/bootc-sync pushed (from main at 09de33a9, which has the install command's merge e37f8ff8), head 9fe80ca2, signed, six commits:
  - 24afd685 bootc patch 0002, all four hunks (the add-ons hunk compiles only in this run's element build);
  - f36fcde6 the cleaner rouge-staged-entries with its unit (ordered only before bootc-fetch-apply-updates) and unit tests in the lint jobs;
  - 1191a9f5 updates part P: 3 cuts after rollback, 3 resets inside the finalize, 2 cuts after switch, and P-clean (planted torn folder removed, real staged update left alone, no ordering cycle); each criterion cites bootc as built failing it in trial runs 50719866113 and 50730660452;
  - 7c5f3813 integrity suite: every start that reaches a login is checked for an ordering cycle, a failing <test>-OC result if found;
  - e1363b62 docs in os/docs/install.md;
  - 9fe80ca2 base.yml builds this branch (drop at merge).
  - Base run 50734787378, waited on with an end at 110 minutes.
- 2026-12-21T05:24Z Window after rollback on aarch64, second watch: the same (writes reach the partition at 27, 63 and 158 s after bootc rollback; at 63 and 158 s after bootc switch); n=2 each.
- 2026-12-21T05:26Z Coordinator: base/bootc-sync is pushed by the agent (9fe80ca2; 11 files, +779/-13; run 50734787378): the patch with its four places, the cleaner with its unit and tests, part P of the updates tests (3 cuts after a rollback, 3 resets inside the finalize, 2 cuts after a switch, and the cleaner's VM check), and the ordering-cycle check on every test start. Both outside readers are started on the patch and the cleaner, from an empty folder outside the repository holding only the prompt, with the project's name replaced in it
- 2026-12-21T05:35Z Second round started on the outside reviews' rulings (A1-A5 patch, B1-B5 cleaner). Run 50734787378 (first run of the branch) still going; I will not push under os/ until it ends, so its P and integrity results are read first.
- 2026-12-21T05:35Z Coordinator: both outside reviews of the patch and the cleaner read (started from an empty folder outside the repository, the project's name replaced; neither opened a file). Both: keep the patch with changes, do not ship the cleaner as it is
  - the cleaner can destroy the live boot entries: after a cut inside the exchange, both folder names can point at the same directory, and the cleaner then deletes the live set through the staged name. Must fix, with that state built for real and the cleaner seen to destroy it first
  - the cleaner can write to a partition whose check failed (it mounts it by itself), and it sits on the start-up path where a slow partition holds every start. Must fix: use the system's own mount after its check, and run before the update units only
  - the patch: the second reader says syncfs on this filesystem sends no cache flush to the drive, so on a real disk the frees could still land first; our cuts were all in VMs. To be read in the kernel source at our pin and seen with block tracing, then an fsync after every syncfs
  - to check by reading: whether a cut while a new UKI is written can leave a torn file that a retry skips
  - accepted and documented, not fixed: a sync that fails after the exchange; the old-layout migration; the wording of what the cuts prove is toned down to what was measured
  - not done: a retry timer, a fallback UKI, cuts inside the sync calls, centralised removal in bootc
  - the first reader declined to look for link or mount redirections in the cleaner; the second did that reading. Not worked around
  - if the cleaner is not solid after this round, the patch merges without it
- 2026-12-21T05:38Z Round two, patch part:
  - A1 confirmed by reading Linux v7.3.8 (our pin): syncfs ends in sync_blockdev with no cache flush (fs/sync.c:30-71, block/bdev.c:271-276; vfat has no sync_fs, fs/fat/inode.c:971-980), while fsync of a FAT file or folder ends in blkdev_issue_flush (fs/fat/file.c:187-202, dir.c:905).
  - Patch v3: one helper sync_esp (syncfs then fsync on one descriptor) at the four earlier places, the removal (replacing a bare fsync), the add-ons removal, after the garbage collection and after delete; header gives the kernel lines, A4's accepted points and A5's measured/not measured. 42 insertions, 8 deletions in four files.
  - A2: the UKI is written to a temporary name, fsynced, renamed, folder fsynced (cap-std-ext 5.1.2 dirext.rs:783-818) and always replaced, never skipped by name (boot.rs:2156-2158, write_pe_to_esp 1456-1510); on FAT the rename leaves it 0 bytes until writeback (measured earlier), and the next switch rewrites it.
  - Building bootc v3 for aarch64 locally (through the heavy lock) for the compile and a block-trace trial.
- 2026-12-21T05:45Z Round two, cleaner part (local, not pushed):
  - B1 seen failing: on a real FAT image with loader/entries and loader/entries.staged edited to one cluster, today's cleaner removed the live set (both orders of the two names, no fsck: entries empty afterwards). With fsck.fat -a first, one name is truncated and opening it gives EIO.
  - New cleaner: decides everything before removing; removes nothing unless the live entries each name an existing non-empty UKI and entries.staged is shown not to be the same folder (same names and bytes, or a file starting on the same block by FIBMAP: proven on the image, 2838 = 2838); any read error leaves. On the four shared-folder images it left everything; on a normal leftover it removed it.
  - B2/B3: uses /boot as systemd mounted it (Requires and After boot.mount, so not after a failed check), no own mount, no EFI variable, no namespace; off the way to the login (DefaultDependencies=no, wanted by multi-user.target), before bootc-fetch-apply-updates only, JobTimeoutSec, TimeoutStopSec, RefuseManualStart.
  - Lock: bootc takes no lock around its partition writes; every bootc command holds the composefs repository's flock shared (composefs 0.10.0 repository.rs:1598), so the cleaner takes it exclusive without waiting and keeps it to the end.
  - B4/B5: syncfs then fsync, no machine-wide sync, no tool called; 23 unit tests pass on macOS and Linux (user and root).
  - Trace trial, bootc as built: after renameat2 and the removal, bootc's fsync wrote the FAT and was flushed, while the exchange's folder writes came later by writeback.
  - bootc v3 still compiling for aarch64.
- 2026-12-21T05:56Z Waiting: run 50734787378 (the branch's first run) still in progress at 05:59Z, my wait ends 07:12Z; bootc v3 compiling locally for aarch64 since 05:39Z (the last build took 22 min). Round-two commits are local (5b466c2b patch v3, 75306b4d cleaner, ddb8d2a2 docs); I push only after the run ends, so as not to cancel it. Cleaner trial in the VM (as-built image, the new program and unit from /run): a planted torn folder removed and bootc works; a copy of the live set left (priority 3, 'same files'); with an update staged, nothing done; with the repository lock held by another process, nothing done; multi-user.target does not wait for the unit; no ordering cycle.
- 2026-12-21T06:03Z A1 observed in the block layer (aarch64 VM, block_rq_issue and bootc's syscalls in one trace around bootc rollback; W-esp a write to the partition, W-fat a write to its FAT, FLUSH a cache flush):
  - as built: renameat2, unlinkat x3, fsync -> W-esp x3, W-fat x2, FLUSH; the exchange's folder writes come later by writeback, after that flush;
  - syncfs alone (v1): renameat2, syncfs -> W-esp x2, unlinkat x3, fsync -> W-esp x2, W-fat x2, FLUSH: no flush between the exchange's writes and the frees, as the kernel source says;
  - v3: renameat2, syncfs -> W-esp x2, fsync -> FLUSH, unlinkat x3, syncfs -> W-fat x3, W-esp x3, fsync -> FLUSH.
  - bootc v3 compiled for aarch64 (all hunks, add-ons included; the error contexts of all seven sync calls found in the binary).
- 2026-12-21T06:03Z Waiting: run 50734787378 at 06:20Z is still building the two images (bootc changed, so everything above it rebuilds); integrity and updates follow. Wait ends 07:12Z. Nothing else of mine is running.
- 2026-12-21T06:06Z Round two pushed to base/bootc-sync at 06:04Z, head ddb8d2a2 (5b466c2b patch v3, 75306b4d cleaner reworked, ddb8d2a2 docs); this cancelled run 50734787378 as asked. New run 50740025544; waiting until 08:20Z at the latest (the image rebuilds above bootc, then integrity and updates).
- 2026-12-21T06:07Z Coordinator: round two read (the agent's report, the cleaner's code and its unit line by line). The reviewer's point on the patch is confirmed by measurement, and it mattered
  - in the kernel at our pin, syncfs on this filesystem ends in a write of the buffers with no cache flush; fsync on a FAT file or folder does send one. The block trace shows it: with the first patch (syncfs alone) no flush went out between the exchange's writes and the frees, so a real drive could still have written them in the wrong order. With the new patch a flush follows each
  - no power cut in a VM could have shown this: a killed VM keeps the guest's writes in the host's cache. The 60 clean cuts proved the order of writes, not their arrival on a drive
  - the cleaner now decides everything before its first removal, on a real image with both names on one folder it leaves everything, and it uses the system's checked mount and bootc's own repository lock
  - the UKI question is answered by reading: always written under a temporary name and renamed, never skipped
  - both outside readers are doing a second pass on the new patch, cleaner and unit while run 50740025544 runs; only a finding that breaks a start or loses data reopens the round
- 2026-12-21T06:23Z Coordinator: second pass of both outside readers on round two, read and ruled on. The patch's order of writes and flushes holds for one writer on the success path, both say. The cleaner does not pass yet
  - it can still free the live set: a rollback killed after its exchange and before its sync leaves the exchange in memory only; the cleaner in the same start then removes what is, on the disk, the live set. Fix: a flush before its first removal
  - its unit pulls the partition's mount and check into the start-up transaction, so every start would wait for them before login and a check that hangs would stop the start. To be measured on our image first, then the mount is triggered by the program itself, off the start-up path
  - the staged marker is checked before the lock; one disk query's error is taken as a pass
  - documented, not fixed: two bootc commands at once; the exchange itself when the two names' entries lie in different sectors (to be measured on our disks: which sectors, how often)
  - this is the last round for the cleaner. If it leaves anything of weight open, the patch merges alone and the cleaning becomes a step of the update command (T265) instead of a unit at start
- 2026-12-21T06:25Z Round three (C1-C5, P1-P3) started on top of ddb8d2a2. C4's measurement first, then the checks seen to fail for C1-C4, then the fixes.
- 2026-12-21T06:29Z Round three, unit tests first: 9 new checks (C1 sync before the first removal and leave if it fails; C2 marker read under the lock, an error on it leaves; C3 FIBMAP error or 0 on a non-empty file leaves; C4 /boot opened after the lock and checked by the descriptor's mount id, rw in both option sets; C5 .conf in capitals). Against the pushed cleaner: 6 failures, 4 errors. After the fix: 32 tests OK on macOS, and on Linux as a user and as root. Unit no longer Requires boot.mount. Next: images in a VM for C4's measurement (pushed unit vs fixed, with and without a hung check of the partition) and the C1 block trace.
- 2026-12-21T06:32Z C1 seen to fail in a VM (block trace, cleaner as pushed): after an exchange of loader/entries and loader/entries.staged made in memory and not synced (renameat2 from a test program), the cleaner gives: x:renameat2 cleaner:unlinkat x2 cleaner:syncfs cleaner:W-fat x5 cleaner:W-esp x4 cleaner:fsync FLUSH. The FAT's frees are issued before the folder writes of the exchange, with no flush between. Fixed cleaner's trace running.
- 2026-12-21T06:33Z C1 fixed and seen in the same VM trial (fixed cleaner): x:renameat2 cleaner:syncfs cleaner:W-esp x4 cleaner:fsync FLUSH, then cleaner:unlinkat x2 cleaner:syncfs cleaner:W-fat x5 cleaner:W-esp x3 cleaner:fsync FLUSH. The exchange's folder writes are on the disk and flushed before the first removal.
- 2026-12-21T06:43Z C4 trial images built locally from main's TEST image (sealed with test keys): pm (installed), pu (cleaner and unit as pushed), puh (pu, and the partition's check hangs: systemd-fsck@ replaced by sleep infinity), pf (as fixed), pfh (pf with the hang). Measuring 3 starts of each in a VM now. Also running P3 (loader/'s directory slots after three updates and a rollback) and a local build of bootc with patch v4 (P1: a sync before removing a staged folder found, after add-ons put in place, one descriptor per exchange).
- 2026-12-21T06:53Z C4 measured in a VM (aarch64), 3 starts each:
  - main's image (no cleaner): local-fs.target reached at 1.6-2.0 s, boot.mount begins 20-50 ms after it (something reads /boot); userspace 2.05-2.78 s.
  - cleaner and unit as pushed: boot.mount and the partition's check begin before local-fs.target, which becomes active in the same ms as boot.mount (1869/1869, 1617/1617, 1600/1600 ms); userspace 2.01-2.44 s.
  - as pushed, with the partition's check made to hang: no login in 300 s; console: 'A start job is running for File System Check on /dev/disk/by-diskseq/9-part1 (4min 47s / no limit)'. Seen to fail.
  - fixed: boot.mount begins after local-fs.target (1608 > 1582, 1574 > 1541 ms); userspace 2.03, 1.98 s. Hung-check case running.
  - P3 measured: on a disk installed by make-disk-subvol, after 3 updates (staged) and a rollback, the short entries of entries and entries.staged were slots 5 and 8 of loader/, both in its first 512-byte sector, every time.
  - Local build of bootc with patch v4 (P1): SUCCESS (aarch64, 12 min).
- 2026-12-21T07:02Z C4, the hung-check proof does not hold, and not because of the cleaner:
  - fixed cleaner and unit, check made to hang: no login in 300 s. Console: three start jobs waiting, 'Automatic Boot Loader Update', 'Update Boot Loader Random Seed' and the check.
  - systemd-boot-update.service and systemd-boot-random-seed.service (systemd's own) are After=local-fs.target, Before=sysinit.target and run bootctl on the partition, so they wait for its check; systemd-fsck@ has no time limit (TimeoutStartUSec=infinity). Our unit is After=sysinit.target and never starts.
  - So a hung check of the partition stops the start on main too; checking that with main's image plus the hang now.
  - What the fix does prove: local-fs.target is reached before boot.mount begins, start time unchanged.
- 2026-12-21T07:10Z Round three pushed to base/bootc-sync: ef85009c (patch 0002 v4: P1, header P2 and P3) and 8cd45177 (cleaner C1-C5, unit, tests, P-clean check, docs). Run 50748802913 started 07:09Z; it cancels 50740025544, as agreed. Waiting for it until 09:20Z (the usual length plus ten minutes). Meanwhile the report goes to the coordinator.
- 2026-12-21T07:10Z Round three report sent to the coordinator. Open: run 50748802913 (wait ends 09:20Z). Not covered by T270: a hung check of the partition at start stops the start on main too (systemd-boot-update and systemd-boot-random-seed before sysinit.target, check with no time limit); measured in a VM with main's image.
- 2026-12-21T07:11Z Coordinator: round three's report read. Every item of the second pass is answered with a check seen to fail first; run 50748802913 on head 8cd45177
  - the flush before the cleaner's first removal is shown in the block trace: before, the frees went out ahead of the swap's writes; after, the swap is flushed first
  - the unit as pushed did put the partition's mount and check before local-fs.target (measured); fixed, the mount begins after it and the start's time is unchanged
  - one result against my request: a check of the partition that hangs stops the start on main today, cleaner or not, because two of systemd's own units read the partition before sysinit.target. Not this task's: a task of its own, queued
  - the two folder names' directory entries were in the same sector of loader/ at all four moments looked at (after an install, three updates and a rollback), so the exchange was one sector write each time; not ruled out for a fuller loader/, not measured on a disk made by the install command
  - I read the round's diff when the run is green, then merge
- 2026-12-21T08:34Z Run 50748802913 on 8cd45177: failure, 82 min. Part P passed on x86_64: P-a, P-b, P-c and P-clean, with the new check that boot.mount begins after local-fs.target. Integrity, F and MS passed. Part I failed.
  - Cause: my ordering-cycle hook (7c5f3813) was installed when integrity.py was imported. updates.py part I imports integrity for helpers, so every install test failed with AttributeError ('NoneType' object has no attribute 'out'). I2 and I3 failed after it: no installed disk.
  - Fixed in 4cc1ea05: the hook is installed by integrity's main only. Checked locally that importing integrity no longer replaces vmtest's login (before the fix it did).
  - Run 50761201774 started about 08:38Z; waiting until 10:10Z.
- 2026-12-21T09:23Z Run 50761201774 on 4cc1ea05: updates all green on x86_64 (F, I, MS, P; I1-I3 now pass). Integrity: 6 of 7 jobs green.
  - The memory job failed on D3's timing bound: the machine area took 2.02 s and 2.12 s at disk X's starts, against a bound of 2 s. The other three starts took 0.55-0.99 s.
  - Nothing of T270 touches the machine area, and the same job passed in run 50748802913 an hour earlier. I read it as runner load.
  - Started a re-run of the failed jobs (attempt 2). Waiting until about 10:15Z.
- 2026-12-21T09:27Z Coordinator: D3's failure was its own limit (2 s), raised on main at 7097a701; run 50761201774 is taken as read for T270. I have stopped waiting for the re-run (attempt 2, left to finish), merge nothing and start no run. Round three is with the coordinator for reading and merging; head of base/bootc-sync: 4cc1ea05.
- 2026-12-21T09:40Z Coordinator: round three read by both outside readers (started from an empty folder, the project's name replaced; first lines read: that folder as working directory, no instructions file loaded). Both still find faults of weight, so the rule announced for this round applies: the patch merges alone, the cleaner leaves the branch.
  - Both, independently, as their first finding: a transient write-back error after an exchange is consumed by the failing command; a later command or the cleaner then syncs successfully and its removal frees what the disk still names. Not covered by the patch and wrongly described in its header. It needs a write error on the EFI partition at that moment and a second command in the same start; main today has that exposure and more
  - In the patch, small: an exists() guard that can skip the sync before a removal; no sync after one removal; error paths that skip the final sync; descriptors opened after the writes in three places; two overclaims in the header
  - In the cleaner: it can run again during uptime; it holds the repository lock across the automount; a hung mount leaves the unit failed; an entry naming a file in the staged folder passes its check; unit ordering at shutdown
  - Ruling: the cleaner is parked on base/staged-cleaner and becomes a step of T265's update command (run before staging, not a unit at start, which removes five of those findings by construction); the patch gets one bounded round of the readers' own smallest fixes and a header that says only what is true; the marker for a failed exchange is placed in T265 (our command refuses a second try after a failed one until a restart). Then one run, my read, merge, with no further outside round
- 2026-12-21T09:44Z Round four (the bounded one) started; both readers' outputs read.
  - A, step one: the cleaner parked, whole and as it is, on base/staged-cleaner at 4cc1ea05 (pushed). No workflow runs on that branch: base.yml's push trigger names main and base/bootc-sync only, and updates.yml runs only when called or by hand.
  - B1 to B4 written in the bootc source; the header (B5) next, then the build, the checks seen to fail first, and the removal of the cleaner from base/bootc-sync.
- 2026-12-21T09:51Z A done (in the worktree, not yet committed):
  - the cleaner removed from base/bootc-sync: program, unit, its 32 unit tests and their line in base.yml, its lines in bootc-config.bst, P-clean and its helpers (the cleaner's log, the mount timing, the ordering-cycle count of P), the docs that described it. The ordering-cycle check of the integrity suite stays.
  - P-a now stands without the cleaner: after each cut the machine runs the image it ran (the update not applied), bootc status works, the partition's check finds nothing, and the staged entries left on the partition are whole (read directly, sizes); after the last cut, the next bootc switch works and stages whole entries in their place. The second cut's switch already goes through bootc's own removal of the leftover folder.
  - the doc says what a person meets after a cut just after staging until T265: the update not applied, and the next update removes what was left; for an empty staged entry, the exact message and the one command that clears it (rm -rf /boot/loader/entries.staged, seen to work after each of 10 cuts in run 50719866113).
  - logged on T265: what the cleaner proves, the eight open findings, and both readers' sequence for the marker.
- 2026-12-21T10:00Z B1 to B3, the checks seen to fail first (block traces in an aarch64 VM, a new case of the trial harness, bootc with patch v4 bound over the image's; no cut):
  - B2/B3 reach bootc's removal of a staged folder in rm_staged_type1_ent the way a cut does: an update staged, its marker in /run removed (a cut loses /run), then a switch to the same image, whose stream is still in the repository.
  - v4, that removal whole: 'syncfs, flush, unlinkat x3, then writes with no sync of bootc's before its next steps'.
  - v4, that removal failing part way (a tmpfs mounted inside the folder, so its last rmdir gets EBUSY after the entries are unlinked): the trace ends 'syncfs, writes, fsync, flush, unlinkat x4' and bootc exits with 'Removing staged bootloader entry: Device or resource busy': nothing put on the disk after the removal.
  - v4, the removal in write_type1_entries failing the same way (switch to an image not pulled): ends 'syncfs, writes, fsync, flush, unlinkat x3', exit with 'Removing loader/entries.staged: Device or resource busy'; no sync after.
  - B1 (the exists() guard) cannot be shown failing without a fault in stat or a second process racing it; not tried.
  - Same B3 change added to the two other removals of a found staged folder (write_type1_entries and rollback): sync after, also on a failure, first error returned.
  - v5 build running (bst, aarch64); the same traces with it next.
- 2026-12-21T10:08Z B4 and B5 written (patch 0002 v5; compiled once for aarch64 with bst, 18 min, before the last two syncs were added; the final form is building):
  - B4: the descriptor is now opened before the first change in write_type1_entries, delete_type1_conf_file and around the finalize's garbage collection, and kept to the sync after; the finalize's add-ons step opens loader/, their parent, not the partition's root (the second reader's 7b, one line).
  - B3 also covers the garbage collection at the finalize and the add-ons' removal: the sync runs, then the first error is returned.
  - A sync before the removal of staged add-ons at rollback and at delete, as for the staged entries.
  - B5, the header: a write error that clears is listed as not covered, with the sequence and T265 as where it is handled; the claim that a later command's sync narrows it is gone; 'a cut inside a sync leaves the step before it' became 'a sync that returned has put the step before it on the disk, on a drive that honours flushes'.
  - The second reader's 7a, read in Linux v7.3.8 within the ten minutes, not measured: the short directory entries an exchange rewrites are plain block-device buffers (__fat_write_inode), so an error on them is recorded on the device's mapping, not on the file system's s_wb_err, and is reported once, by sync_blockdev's check, to the first sync of the device, possibly another process's. Errors on the FAT and on folder slots do reach s_wb_err. The header and esp_fd's comment say this.
- 2026-12-21T10:23Z B1 to B3 with v5, the same traces (bootc v5 bound over the image's, aarch64 VM):
  - B2, rm_staged_type1_ent whole: 'unlinkat x3, syncfs, its writes to the FAT and the partition, fsync, flush' right after the removal (v4: no syncfs there).
  - B3, rm_staged_type1_ent failing part way after two entries were unlinked: the trace ends 'unlinkat x3, syncfs, writes, fsync, flush', then bootc exits with 'Removing staged bootloader entry: Device or resource busy' (v4: exit right after the unlinks).
  - B3, write_type1_entries: the removal failed at once this time (the mount point came first in the folder; nothing unlinked), and a sync followed before the exit (v4: none). So the code path is shown, a part-way failure there is not.
  - Traces and logs kept under the build folder (esp-pieces/r4).
  - Pushed to base/bootc-sync, three commits on 4cc1ea05:
  - fc3f4d4d the cleaner leaves the branch, P-a without it, the doc
  - f36451b6 patch 0002 v5
  - e15757e0 merge of origin/main (one conflict, base.yml's push trigger: main's paths kept, with the branch line of 9fe80ca2)
  - Run 50779423441 started about 10:23Z. Waiting until 11:28Z (65 minutes), then one question to the coordinator.
- 2026-12-21T11:26Z 11:26Z: the 65-minute wait for run 50779423441 ended with the run still going. Images (x86_64 and aarch64, so patch v5 builds on both) and lint are green; the updates jobs (F, I, MS, P), integrity and accounts are still running. Asked the coordinator once whether to keep waiting (about 12:10Z) or leave the reading to it.
- 2026-12-21T11:26Z Run 50779423441's reading is the coordinator's (its waiter reads every job when the run ends); I have stopped waiting and am done unless called. Scratch under build/esp-pieces is kept for the coordinator's clean-up after the merge.
- 2026-12-21T11:43Z Coordinator: run 50779423441 on e15757e0 read: green, every job, 79.8 min (the images 54 and 42 min, the updater rebuilt). Updates P: P-b pass (3 cuts after a rollback), P-c pass (3 resets inside the finalize), P-a pass (2 cuts after a switch, then the next update); 3 results, 0 failed. Merged to main with no further outside round, as ruled. With the merge: os/tools/make-disk-subvol accepts a partition node that udev made in between, and the kernel's required options gain the system calls a slimmed kernel can drop
- 2026-12-21T11:55Z answered: option 4 (Not now); But let's keep a running list of patches that we should upstream, with this one in it.
- 2026-12-21T11:57Z started
- 2026-12-21T11:57Z Coordinator: the owner's answer read here, on reporting the missing sync to the updater's project: 'Not now; But let's keep a running list of patches that we should upstream, with this one in it.'
  - Nothing is reported. The list is os/docs/upstream.md, with this patch first and the three other changes that belong in their projects (the updater's stale-state fix, two of Flatpak's); the rule is in AGENTS.md
- 2026-12-21T11:57Z checked: A test: stage an update, cut the power within seconds, start: bootc status works, a new update stages and starts, a rollback works (seen failing without the fix)
- 2026-12-21T11:57Z checked: Both outside readings, with the boot-pieces tool
- 2026-12-21T11:57Z checked: The owner is asked whether to raise the missing sync with bootc's project
- 2026-12-21T13:03Z Coordinator: main's run 50793112269 on the merge (e7d151f4) is green, every job, 73.5 min; the dev image is published with the patched updater.
  - On the lab PC (NVMe with a volatile write cache, the dev account signed in): the update to that image staged in 5 s and ran after one restart, 0 failed units, start in 16.1 s, the staged folder gone, two entries and two kernel images on the EFI partition and nothing foreign beside them.
  - With the patched updater running there: a rollback queued and then undone, no restart: 58 and 57 ms, 12 and 11 flush requests on the disk during each (the disk's own counter), the entries back to their first contents.
  - A rollback and return across two restarts also done: each came up in the expected version, 0 failed units.
  - My first count read the wrong column of the disk's statistics (discards) and showed 0; counted again on the right one.
  - Item 2 of this task (the tidy step as its own unit) was set aside after three review rounds and is carried by T265 as a step of the update command; the cleaner is parked on base/staged-cleaner
- 2026-12-21T13:03Z done
