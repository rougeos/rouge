---
id: T270
title: Updates: a power cut just after staging blocks every later update
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T03:48Z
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

## Done when

- [ ] A test: stage an update, cut the power within seconds, start: bootc status works, a new update stages and starts, a rollback works (seen failing without the fix)
- [ ] The tidy step is its own small script and unit, ordered before anything that stages;
  - it removes only loader/entries.staged and its temporary files, only when nothing is staged, follows no link, and says what it removed
- [ ] Both outside readings, with the boot-pieces tool
- [ ] The owner is asked whether to raise the missing sync with bootc's project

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
