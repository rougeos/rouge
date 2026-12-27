---
id: T261
title: Hardware variants: a variant's boot pieces on the EFI partition, kept in step with the image
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-26T17:36Z
---

## Goal

The Mac hardware coordinator's need beside T-no-TPM (2026-12-19): a variant's boot pieces on the EFI partition (on Apple Silicon: the second stage of its loader, U-Boot and the device trees), written at install and kept in step at every update and rollback, so that the machine starts on its own.

Today bootc and our sealing write systemd-boot and the signed UKI only.

To find: where a variant declares such files, who copies them and when (install, update, rollback), what happens when an update is interrupted between the pieces and the image, and what signing means on a machine whose firmware does not check ours

## Choice

On an Apple Silicon Mac, the file that starts everything (the loader, the device trees, U-Boot) sits at one fixed place on the EFI partition, and Apple's boot chain gives no second slot and no fallback.

Our updates will replace it safely against power cuts (measured), but if a published one is simply bad (it hangs), the Mac stops before any of our code runs, and a person must hold the power button and pick macOS or a recovery to repair.

The Mac team says the file changes only when the device trees, its loader or U-Boot change, not with ordinary kernel updates (four of its recent kernels had the same one). Do we accept that risk?

1. Accept, with the Mac team's gate as the guard: before any image with a changed boot file is published, the previous kernel is started with the new file on real Mac hardware, and an automated check shows device-tree changes are only additions. The update stays one ordinary update.
2. A changed boot file is never part of an automatic update on a Mac: the update waits for the person to say yes, with the risk stated; every other update goes on by itself.
3. Ask the Mac team for more first: a way for its first-stage loader to fall back from a file it cannot read (it says that is a small change, but it only applies to new installs and does not catch a file that hangs), then accept with the gate as in the first option.

Lean: 1

## Answer

- 2026-12-21T02:29Z option 3: Ask the Mac team for more first: a way for its first-stage loader to fall back from a file it cannot read (it says that is a small change, but it only applies to new installs and does not catch a file that hangs), then accept with the gate as in the first option.; Let's explore if there are other ways to mitigate this. For example: could we have a neverchanging very basic UEFI that then hands off to a different component? And that initial mini system never updates or something. Or only updates if REALLY needed, but doesn't need to update in 99% of the cases.

## Done when

- [x] A proposal with a trial, then the form chosen, built and in the variant guide

## Log

- 2026-12-19T13:41Z started
- 2026-12-19T13:41Z Coordinator: started, now that T260's stage one is on main.
  - Stage one of this task is a proposal with trials (an agent, in a virtual machine on the Mac); the form is chosen from it before anything is built into the image
- 2026-12-19T13:42Z started
- 2026-12-19T13:42Z Read the install, seal, update and fallback paths at origin/main and the installer on base/delivery-install;
  - making a trial VM (build/mac-vm-esp) from base run 50490206019 to list the ESP after install, update and rollback
- 2026-12-19T13:43Z Coordinator: the Mac side's answers relayed to the agent as claims (one fixed path read by a first stage with no second slot; the piece built from the kernel's device trees, their loader and U-Boot, about 3 to 14 MiB; a second, per-machine file written once at install and never touched by updates; the device tree cannot come from the UKI on that machine).
  - Asked the agent to examine rather than accept: a rename on FAT under a power cut, and the promise that a piece made for one image starts the previous one
- 2026-12-19T13:44Z The other team's answers received (via the coordinator): one fixed-path piece, m1n1/boot.bin, built from the deployment's device trees, plus a per-machine vendorfw file never touched by updates;
  - UKI device trees ruled out for that family.
  - Read bootc 1.17.6 (no boot counting in the composefs backend; rollback only reorders entries; global UKI addons are not reverted at rollback), systemd 261.5's stub (dtb/dtbauto and addon device trees) and Linux's vfat rename (a rename over a file is three unordered writes without dirsync).
  - VM image downloading
- 2026-12-19T13:48Z Trial VM disk being sealed and installed (run 50490206019);
  - a second image B (same build, sealed with a stamp) being sealed and pushed to a trial registry in the OrbStack machine, for the update and rollback listings and the cut-off trials
- 2026-12-19T13:59Z Cut-off trial on the VM's real ESP (stand-in 14 MiB piece):
  - the protocol the other team proposed (write .new, fsync, rename over, fsync the folder) followed by a power cut 1.3 s later left /m1n1/boot.bin EMPTY:
  - the folder fsync wrote the FAT (old chain freed) but not the renamed file's directory entry, and the boot-time fsck.fat then truncated boot.bin to 0 bytes and kept the new piece as /FSCK0000.REC.
  - Repeating it, then trying a protocol that holds the old file open and fsyncs the renamed file
- 2026-12-21T00:42Z Resumed after an interruption of the harness.
  - Remaining: a check of the VM left running, at most an hour of cut-off trials for a write protocol on FAT that no power cut can leave unstartable, then build/esp-pieces/proposal.md
- 2026-12-21T00:50Z Loop cut trials: the proposed protocol on the ESP as systemd mounts it emptied boot.bin in 6 of 6 cuts (c3, c3b, l1, three l1b), always through the boot-time fsck.fat -a.
  - With the ESP mounted dirsync the first cut left boot.bin whole; a batch of six more dirsync cuts and three of 'hold the old file open, fsync the renamed file' is running.
  - Offline: fsck.fat -a on the cross-linked state a dirsync rename can leave for one sector write truncates the SECOND entry in folder order, so boot.bin must come first in its folder
- 2026-12-21T00:58Z Trials done. Proposed protocol (rename over, folder fsync) on the ESP as mounted today: 6 of 6 cuts left boot.bin empty after the boot-time fsck.
  - ESP mounted dirsync: 7 of 7 cuts left boot.bin whole (old or new); holding the old file open and fsyncing the renamed file: 4 of 4 whole.
  - A dirsync rename takes about 1.5 ms (VM); fsck.fat -a keeps the first of two cross-linked entries in folder order. My VM is stopped (disk kept, build/mac-vm-esp, 6.7 GB), trial registry removed.
  - Writing the proposal
- 2026-12-21T01:01Z Proposal written (build/esp-pieces/proposal.md): pieces declared with hashes under /usr/lib/rouge/variants/<name>/esp/ with a manifest and two classes (image, machine);
  - our tool copies them with the ESP mounted dirsync, at shutdown after bootc finalizes and checked again at each start; the proposed rename protocol is rejected on the evidence.
  - Stage one done, for the coordinator to choose
- 2026-12-21T01:02Z Coordinator: stage one's proposal read whole (build/esp-pieces/proposal.md, 19 power cuts in a VM).
  - Chosen: a variant ships finished pieces with a manifest under /usr/lib/rouge/variants/<name>/esp/ (class 'image', kept in step; class 'machine', never touched by updates);
  - a tool of ours copies, with the partition mounted dirsync and the piece first in its folder; at shutdown and again at each start.
  - One change to the proposal, mine: the copy goes BEFORE the updater's last step at shutdown, not after.
  - Written after it, a power cut between the two starts the new kernel on the old piece, which is the reverse of the promise the Mac side made and the one the proposal itself says device trees do not give;
  - written before, the only mismatch left is the promised one. The automatic check of the partition at start stays.
  - The Mac coordinator is told that its protocol empties the file, with the six questions.
  - The risk that a bad piece stops a Mac before our code runs goes to the owner with the Mac side's answer on a second slot
- 2026-12-21T01:02Z Stage two started: building the chosen form on base/esp-pieces (b2 with the copy BEFORE bootc's finalize at shutdown, dirsync protocol, manifest under /usr/lib/rouge/variants/<name>/esp/)
- 2026-12-21T01:04Z Read for the build: bootc 1.17.6 lets a staged deployment be held back (finalization_locked in /run/composefs/staged-deployment, bootc's own download-only state: finalize then logs 'Won't finalize');
  - another deployment's tree can be mounted with fs-verity required through 'bootc internals cfs --system mount' (tried in the VM).
  - Two catches for the tool: a second mount of the ESP shares its superblock, so dirsync must be checked on the superblock and set by remount;
  - the default entry must be read from systemd-boot's variables and bootc's sort keys
- 2026-12-21T01:16Z Mac team's answers relayed: /m1n1 holds only boot.bin, made first; their first stage fails on a chain into a free cluster and reads a cross-linked boot.bin cleanly;
  - their ESP is 500 MiB, so the free-space refusal now says what to remove.
  - Found while testing the tool: dirsync cannot be set by a remount (Linux leaves it out of what remount may change), and /boot is usually mounted already, so the tool sets 'sync' on the superblock instead (it orders directory writes as dirsync does, can be remounted, and is put back to async after);
  - the cut test is rerunning with it
- 2026-12-21T01:16Z Coordinator: the Mac coordinator answered the six questions (its reading of its loader, not tried by us).
  - Its first stage fails on a file whose chain runs into a free cluster and reads a file cleanly when two names share its chain, so the old protocol is fatal even without our repair step and the chosen one is safe there too;
  - its folder holds only the boot file, written first; no second slot can be counted on (the first stage is fixed at install and keeps no state, so it could not fall back from a piece that hangs);
  - its EFI partition is 500 MiB, which is tight for three UKIs while an update is staged (told so);
  - its gate for a changed piece is a device-tree check and a start of the previous kernel with the new piece on real hardware. Passed to the agent, building stage two
- 2026-12-21T01:16Z asked: On an Apple Silicon Mac, the file that starts everything (the loader, the device trees, U-Boot) sits at one fixed place on the EFI partition, and Apple's boot chain gives no second slot and no fallback.
  - Our updates will replace it safely against power cuts (measured), but if a published one is simply bad (it hangs), the Mac stops before any of our code runs, and a person must hold the power button and pick macOS or a recovery to repair.
  - It changes at nearly every kernel update. Do we accept that risk?
  - (1: Accept, with the Mac team's gate as the guard: before any image with a changed boot file is published, the previous kernel is started with the new file on real Mac hardware, and an automated check shows device-tree changes are only additions. The update stays one ordinary update.;
  - 2: A changed boot file is never part of an automatic update on a Mac: the update waits for the person to say yes, with the risk stated, while ordinary updates go on by themselves. Since the file changes with most kernels, this makes most Mac updates manual.;
  - 3: Ask the Mac team to make the boot file change rarely first (only the device trees for the machine, or trees kept stable across kernels), then accept with the gate as in the first option.)
- 2026-12-21T01:17Z Coordinator: corrected the question to the owner in place (the tool takes no second question while one is open): the Mac side says the boot file changes only when the device trees, its loader or U-Boot change, not at nearly every kernel update as I had written;
  - its installer will make a 1 GiB EFI partition like ours; Secure Boot in its U-Boot will be worked out with TEST keys only
- 2026-12-21T01:20Z Stage 1 pushed: base/esp-pieces dcb21e5b (the tool with its contract header and the write protocol, its unit tests in the lint step, updates part E: the write under 5 power cuts). base run 50706753017.
  - Before the push: the 24 unit tests pass on the Mac;
  - part E's test ran by hand in my VM under HVF with the tool put in /run: 4 of 4 cuts left a whole piece (14 MiB), with a 0-byte piece.bin.new left behind in each, which the next write removes.
  - Stages 2 and 3 go on locally while the run goes
- 2026-12-21T01:21Z Coordinator: stage 1 (the write) is pushed, run 50706753017.
  - One change by the agent, accepted: the partition is made synchronous with 'sync' through a remount, not 'dirsync', because a remount cannot set dirsync and the partition is usually mounted already (a second mount shares the first one's flags);
  - checked by hand in its VM, 4 of 4 cuts left the piece whole. Asked for: the time the write takes with the flag set, and the flag put back on every exit path
- 2026-12-21T01:23Z Stage 2 committed locally (not pushed: stage 1's run is going): variant-check rule 4 (a manifest with any file in esp/, nothing under /usr/share), seal-image runs the tool's check on the image root and writes esp_piece= lines in its summary, the guide section in os/docs/hardware-variant.md.
  - Measured: a 14 MiB piece written with the sync flag in 0.46 to 0.79 s (six writes, my VM); the flag is put back on failure and on signals, and by the next run after a SIGKILL.
  - 27 unit tests pass; the variant-check test was seen failing without the change
- 2026-12-21T01:26Z Stage 3 under way: the unit (ExecStart the start check, ExecStop the shutdown write; After=bootc-finalize-staged.service so it stops first), make-variant --mkdir, and the VM test's images (pa, pb, ph with stand-in pieces A, B, H).
  - Building them now in OrbStack (seal + install) for the stop-order and hold-back trials
- 2026-12-21T01:35Z Trial images built in OrbStack in 6.5 min (pa, pb, ph sealed by the branch's seal-image, which printed the esp_piece lines; pa installed).
  - Changed after review of my own code: at shutdown a failure holds an update back only where the running image declares pieces, so a fault of this tool never stops an update on a generic machine;
  - any exception counts as a failure there; the log line of a write names the hash it replaced (evidence for 'A started on B's piece').
  - The cut loop uses a path no manifest declares, so the start check cannot mask a torn piece. 31 unit tests pass. Rebuilding the images with these changes, then E1-E7 in my VM
- 2026-12-21T01:58Z Finding (outside this task, reported to the coordinator):
  - a power cut soon after 'bootc switch' leaves loader/entries.staged/<entry>.conf at 0 bytes on the EFI partition, and from then on bootc status, switch and rollback fail ('Parsing bls config: Missing version value') until someone removes entries.staged by hand.
  - Seen twice in my VM with bootc 1.17.6. It broke E3-E7 of my first full run (E1, E2, E5 passed); the test will now remove entries.staged after the E2 cut and record the fault in its evidence
- 2026-12-21T02:11Z Stage 1's run 50706753017 passed (49.7 min; updates E, the 5-cut loop, 8.6 min: 5 of 5 cuts left a whole piece).
  - Second local E run (with the bootc entries cleaned by hand after cuts): E1 to E5 pass, including E3 (a cut after our write and before finalize: A started on B's piece, the start check wrote A's back) and E4 (our write logged before finalize at shutdown).
  - E6 failed because the test switched to B while B was still the rollback deployment; E6 and E7 reordered
- 2026-12-21T02:26Z Coordinator: stage 1's run 50706753017 is green (49.7 min); I read its case in the log: 'C-cuts pass: The write protocol under 5 power cuts' on the x86_64 runner
- 2026-12-21T02:29Z answered: option 3 (Ask the Mac team for more first: a way for its first-stage loader to fall back from a file it cannot read (it says that is a small change, but it only applies to new installs and does not catch a file that hangs), then accept with the gate as in the first option.);
  - Let's explore if there are other ways to mitigate this. For example: could we have a neverchanging very basic UEFI that then hands off to a different component?
  - And that initial mini system never updates or something. Or only updates if REALLY needed, but doesn't need to update in 99% of the cases.
- 2026-12-21T02:30Z Coordinator: the owner's answer is read (option 3, and other ways to reduce the risk: a first piece that never or almost never changes and hands off to a component that does).
  - Put to the Mac coordinator as five questions: what in the boot file truly changes with an image; whether the device trees can live in a separate file chosen by a fixed first piece;
  - whether that piece can fall back from a file that did not reach a good start, with a try count kept somewhere other than the FAT partition;
  - whether updates could then only ever write a new file beside the old; and the first-stage fallback the owner asked for.
  - Stages 2 and 3 of our tool are on hold until it answers (the 'image' class may become 'never replaced in place'), and behind T270 in any case
- 2026-12-21T02:38Z Coordinator: the Mac coordinator answered the owner's direction (its reading of its loader's source; a hardware check is still to come).
  - Feasible, nothing on Apple's side prevents it: a small selector at the fixed path that almost never changes;
  - each update writes a whole new versioned bundle (loader stage, device trees, U-Boot) beside the old one;
  - the selector falls back to the older one when the newer is unreadable, and also when it did not reach a good start, by READING the boot error count that Apple's own firmware keeps (nothing written from the loader).
  - It will also carry the first-stage fallback the owner chose.
  - Asked of it: no file ever rewritten or renamed, pointers included (create and delete only: the name carries a sequence number and the content's hash, one empty marker for 'being tried'), and the hardware check of what the firmware counts on a hang, a watchdog restart and a plain power cut.
  - Our tool's class for this is built after T270
- 2026-12-21T02:39Z Coordinator: the file protocol is agreed with the Mac coordinator: bundles m1n1/boot-<seq>-<first 16 hex of SHA-256>.bin, one empty marker m1n1/pending-<seq>, create and delete only;
  - its selector lists the folder, skips a bundle that fails its name's hash and the pending one when the firmware's error count is not zero, and tells the OS which it started and which it skipped (chosen: rouge,stage2-seq and rouge,stage2-skipped).
  - A plain power cut during a first try counts as a failed try, so our side retries a skipped bundle once before giving it up.
  - Still to come from the Mac side: the check on real hardware of what the firmware counts
- 2026-12-21T03:50Z Coordinator: the Mac coordinator reports (its claim, on an M1): the PMU boot record its selector reads is readable from Linux and matches its selector's source.
  - Still asked of it: what the firmware does to that count on a hang, a watchdog restart and a power cut during a first try.
  - A first test of our image on its hardware is possible once T270 has landed (image from a run's files, its pieces placed by hand, no update path);
  - the update path needs stage 2 here and an arm64 image a machine can pull (T254)
- 2026-12-21T03:51Z Coordinator: the Mac coordinator will take a hand-placed arm64 test image once T270 lands, to check on M1 and M5 what our VM cannot: a kernel with 16 KiB pages against our composefs/EROFS image, fs-verity and btrfs (made with 4096-byte sectors), the boot loader, its keeper and the desktop.
  - It will send the three-case receipt for the boot count (watchdog restart first; hang and power cut at its next hands-on pass)
- 2026-12-21T04:01Z Coordinator: the Mac coordinator's receipt for the firmware's boot count on an M1 (its claims): a clean restart is not counted and a watchdog restart is counted on the first bite (0 to 1, then 1 to 2), both measured;
  - a hang is counted through its loader's boot watchdog, stated as following from the watchdog case;
  - a power cut during a first try is expected to count and is not yet measured (its next hands-on pass, M5).
  - Enough to build our side on: the selector skips a pending bundle once the count is 1 or more, and our OS retries a skipped bundle once before giving it up. Stage 2 still waits for T270
- 2026-12-24T10:25Z Taken up again. It waited for T270, which has been on main since 2026-12-21; nobody had told this task.
  - Stage 1 and stage 2 are built on base/esp-pieces and not merged. Loose files of T270's trials are in its folder, and their final form is on main.
  - The Mac coordinator is asked whether the agreed form still stands, what a Mac lacks without it, and how urgent it is. Then it is placed in the plan.
- 2026-12-24T10:27Z The Mac coordinator's answer: the agreed form stands. The folder's name on the EFI partition is to be declared by the variant, not fixed, so that newer Macs fit too.
  - Without it a Mac gets no newer second-stage loader and no newer device tree with an image update.
  - Nothing of the Mac's is held up by it in the next two days; it is needed before the first Mac that installs to its own disk and updates from there (T474).
  - Placed in the plan after T905. An agent starts on it when T905 or T1178 has landed.
- 2026-12-24T18:12Z started
- 2026-12-24T18:12Z Branch base/boot-pieces (from main): stages 1 and 2 brought over as two cherry-picks, conflicts with today's main resolved; 27 boot-piece and 24 variant-check unit tests pass on the Mac. Not pushed. Writing the stage 3 design page.
- 2026-12-24T18:13Z Stage 3 design page sent to the coordinator (build/t261/design.md); waiting for its answer before building.
- 2026-12-24T18:18Z The Mac coordinator's rules for its selector are agreed and go into the variant guide: which bundle it starts, what it reports as skipped, and that a retry is really started. The design page is accepted; stage 3 is being built.
- 2026-12-24T18:26Z Stage 3 built as agreed and pushed to base/boot-pieces: create-and-delete bundles, confirm at boot-complete.target, one retry, rollback follows the image, room reckoned first, element rouge/esp-pieces.bst; 41 unit tests and the updater's self-test pass on the Mac. base.yml carries the branch trigger line. Waiting for the full run.
- 2026-12-24T18:32Z Read by the coordinator at 46796cfec: the form is right. One point before the merge: at shutdown the bundle that started the computer is never deleted, also when an older version is installed again. Four small ones beside it. Both outside readings are running.
- 2026-12-24T18:35Z Review round 1: the five points are in one local commit (not pushed); 47 unit tests, the updater's self-test and service-check pass.
  - waiting for the outside readings; the run on 46796cfec goes on
- 2026-12-24T18:42Z The outside reading is judged (one of two; the other harness is out of usage until 26 December). Two points must be done: installing a version again after a going back must bring its bundle first, and a retry must not need room for three. The rest makes the program shorter: no change of mount flags, one place that writes, an update held back first and let go when its bundle is there.
  - Open with the Mac coordinator: whether an image's kernel also starts on the bundle of the image before it, and how far back both promises reach.
- 2026-12-24T18:42Z Settled with the Mac coordinator: both promises are given. A new kernel also starts on the bundle before it, as far as an update; until 1.0 over one release, from 1.0 on over six months. A change that cannot keep that goes out in two releases.
  - What holds an old computer to the release in between is not built: a task of its own.
- 2026-12-24T18:49Z Review round 2 done in one commit, main merged, not pushed yet: 54 unit tests and the updater's self-test pass.
  - waiting for the run on 46796cfec to end, also for part E's measured time
- 2026-12-24T20:25Z Run 51643604558 on 46796cfec (stage 3, before the reviews): all green, VM test of the bundle included. Part E 14.3 min, its test step 6 min.
  - round 2 is not pushed yet: told the coordinator the expected time of part E first
- 2026-12-24T20:25Z Run 51643604558 is green: 241 tests pass, 6 recorded as always, none failed. The new part E takes 14 minutes with its preparation, less than the other groups, so it stays one part. The second round is read by the OS coordinator and accepted; it goes up next with one full run. The merge waits for T1487.
- 2026-12-24T20:26Z Round 2 pushed (37dd54795), full run 51661288065 started.
- 2026-12-24T21:05Z Run 51661288065: part E is red in E4 and E7 to E10; E1 to E3, E5, E6 and the power cuts pass. With its agent.
- 2026-12-24T21:05Z Run 51661288065 part E red. E4 is the test (the stand-in selector was not seen by rouge-update's call), fixed locally. E7 to E10 are one fault of the program: a start deletes the bundle it started on, then refuses every write until the next restart.
  - rule sent to the coordinator; nothing pushed
- 2026-12-24T21:07Z Rule of the deleted-under-us bundle built as approved: local commit 568154a33, for the second outside reading (T1487) too; 61 unit tests pass, the new ones seen red without the change.
- 2026-12-24T21:09Z 568154a33 (the note about a bundle a start deleted under itself) is read by the OS coordinator and accepted. It goes into the second outside reading with the rest. Next: the agent's own trial, one push, a full run.
- 2026-12-24T21:25Z Tried in VMs on the Mac (aarch64 under HVF): E1 to E10 all pass with 568154a33. Pushed; full run started.
- 2026-12-24T22:10Z Run 51669691622 on dbbc26c33: part E green; one red test, LV3 (sign-out took 3.4 s where nothing listens on the compositor's socket). Image contents unchanged since 37dd54795, where it passed; looks like a slow moment on the runner. Not rerun; asked the coordinator. build/t261/vm (about 12 GB) kept until green.
- 2026-12-24T22:12Z Run 51669691622, LV3: the compositor's call was over at once, the first program told to end 16 ms later; the 3.4 s are all after that. Nine other runs: 164 to 291 ms. Not this change; cause not recorded.
  - a slow sign-out now leaves its journal and the pressure in LV3's evidence (test only, local)
- 2026-12-24T22:32Z LV3 repair is one local commit, b578fcf13 on base/lv3-repair (not pushed). Planted in a VM: a date that waits was ended 10 of 10, bash's own write 0 of 10; 50 of 50 without planting showed no fault on either.
- 2026-12-25T00:10Z origin/main (T1317, T1495, T1491) merged and pushed (2d3fa1aad): the run the merge rests on has started.
- 2026-12-25T01:25Z Run 51691765782 on 2d3fa1aad: 254 passed, 6 recorded, 1 failed (C-cuts, cut 5). The check at start shortened the pending bundle being written; the confirmed one was whole, nothing else touched. Comes with leaving out the sync flag, not with the merge.
  - a test change is committed locally, not pushed; waiting for the coordinator
- 2026-12-25T01:27Z The run on 2d3fa1aad is read: one red, a bundle that was being written when the power went, shortened by the partition's check at the next start. It still had its marker, and the confirmed bundle was whole.
  - Decided: the check may shorten a bundle that has its marker, never a confirmed one or any other file. The sync flag stays out.
  - The two units get WantsMountsFor=/boot, so that the partition's check comes first. Not RequiresMountsFor=: /boot is let go after two idle minutes, and that stop would carry over to the unit whose stop is the write.
- 2026-12-25T02:59Z Cut test: a shortened pending bundle is allowed (coordinator), sync flag stays out; 40 cuts in a local aarch64 VM: every confirmed bundle whole, nothing shortened (CI had 1 in about 15).
  - both units WantsMountsFor=/boot, not Requires (idle unmount would run the write): check done before the program in every start; unit stays active over boot.mount's idle stop; start time unchanged (multi-user median 4.1 s with, 4.4 s without)
  - pushed with [updates]
- 2026-12-25T03:00Z Correction: multi-user median without the line is 4.2 s, not 4.4 (8 and 9 interleaved starts).
- 2026-12-25T03:32Z Run 51713479044 on 4aa3a999a ([updates]): green, 33 passed, 0 failed; part E 14.8 min, 5 cuts with nothing shortened. The full run before the merge is still to come (after T1487).
- 2026-12-25T03:32Z Run 51713479044 on 4aa3a999a counted by the coordinator; the units' change and the cut test's rule read and accepted.
- 2026-12-25T03:32Z blocked: Finished; the updates group is green. It lands after the second outside reading, which waits for the owner's answer in T1487, and one full run.
- 2026-12-26T12:11Z Review points repaired on base/j1-pieces (local, not pushed): 8b797c96d.
  - Unit tests 82 OK, variant-check tests, service-check, updater self-test pass on the Mac. No image built, no VM run: part E (now with E11) has not run on this code.
  - Also found and repaired: variant-check would have refused a variant listing rouge/esp-pieces.bst.
- 2026-12-26T12:11Z The repairs are read and accepted by the OS coordinator and are on the joint branch. An update never goes in without the start-up pieces it needs, and a computer whose pieces were given up after two failed starts tries them again with the next version. Left: the full run, with its new step E11.
- 2026-12-26T12:35Z The start-up pieces with their repairs are read and accepted, and merged into base/joint-1. What is left is the full run, where E11 runs for the first time.
- 2026-12-26T13:31Z blocked: Its review points are repaired and merged into base/joint-1. It lands with that branch, once the last repairs of its other parts are in and its full run is green.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T15:28Z OS coordinator: the joint branch's images did not build. One check in the start-up pieces' element used a program that the build's sandbox does not have, and two tests of the apps service needed a session folder there. Both are repaired and pushed (c83cb85af); the full run has started again.
- 2026-12-26T17:03Z Step E11 failed again, for a reason of the test: its images lacked the one file that puts the check before the update's last step, so nothing was held back there.
  - The images now have all that the element installs, and a unit test keeps the two lists equal. The update tests run again.
- 2026-12-26T17:35Z checked: A proposal with a trial, then the form chosen, built and in the variant guide
- 2026-12-26T17:35Z unblocked
- 2026-12-26T17:36Z done

## Result

On main. A variant's start-up pieces are kept in step with the image: a new set is tried once, and kept only after a good start. The eleven steps of the test pass, power cuts included.
