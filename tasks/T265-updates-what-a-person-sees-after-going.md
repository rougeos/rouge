---
id: T265
title: Updates: what a person sees after going back to the previous version
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-23T13:30Z
---

## Goal

After going back to the previous version, a person never meets a dead end.

Seen on the lab machine on 2026-12-21:
- after 'bootc rollback' and a restart, an update to the same tag stages nothing ('No changes'), because bootc skips, on purpose, a target it already holds as booted, staged or rollback deployment (read in its source, 1.17.6, bootc_composefs/update.rs validate_update);
- the way forward was a second 'bootc rollback', which is instant and downloads nothing.

The owner, the same day: 'there's no way we'll expose such quirks to users. Find possible solutions and I'll make a call.'

Also read, not measured: after a new version fails to start and the machine falls back by itself, the failed version is held the same way and is not tried again.

## Choice

After someone goes back to the previous version, what should the system do about the version they left?

(Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.)

1. The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.
2. Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.
3. People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.
4. Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.

Lean: 1

## Answer

- 2026-12-21T03:46Z wrote: After a rollback: 1. Never autoupdate again to the broken version. 2. In the settings, we'll still show it as a possible update, but with a big warning about what happened (and no prompts for the user to update). 3. We'll send telemetry back about what went wrong, and the precise version. 4. When a new update becomes available, we can auto-update again, but keep the last known good version as possible rollback.

## Done when

- [x] The owner has chosen what a person sees after going back (and after a version that failed to start)
- [x] The choice is built into the one update command that people, Settings and the timer use, with a test: update, go back, then every path a person can take ends where the choice says
- [x] The guides name no bootc command for an ordinary person

## Log

- 2026-12-21T00:51Z asked: After someone goes back to the previous version, what should the system do about the version they left?
  - (Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.)
  - (1: The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.;
  - 2: Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.;
  - 3: People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.;
  - 4: Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.)
- 2026-12-21T03:46Z answered: After a rollback: 1. Never autoupdate again to the broken version.
  - 2. In the settings, we'll still show it as a possible update, but with a big warning about what happened (and no prompts for the user to update).
  - 3. We'll send telemetry back about what went wrong, and the precise version.
  - 4. When a new update becomes available, we can auto-update again, but keep the last known good version as possible rollback.
- 2026-12-21T03:48Z checked: The owner has chosen what a person sees after going back (and after a version that failed to start)
- 2026-12-21T03:48Z Coordinator: the owner's answer recorded as D185, with the addition typed afterwards (an error signature reported, and automatic updates only to an image whose list of fixes includes it) as a direction with its open points in Q172:
  - how a signature is made, what it is when a person went back by choice, who writes an image's list of fixes, and what bounds the wait when no image claims the fix.
  - Building: after T262, as one update command of ours used by people, Settings and the timer. The report itself depends on the reporting system (D138, Q129)
- 2026-12-21T09:40Z Coordinator: two things arrive here from T270. (1) Removing a leftover entries.staged becomes a step of the update command, before it stages (the cleaner written for T270 is parked on base/staged-cleaner with its tests and its open findings). (2) After an updater command that failed, the update command refuses another try until a restart: both outside readers showed that a transient write error on the EFI partition during an exchange, followed by a second command in the same start, frees what the disk still names as the live entries
- 2026-12-21T09:51Z From T270: what the parked cleaner already proves, and what is still open in it (branch base/staged-cleaner, head 4cc1ea05).
  - Proven, in VMs (aarch64 trials; x86_64 in updates part P, run 50748802913):
  - the order of its writes (block trace, round three, C1): it puts the partition on the disk before its first removal, so the exchange's writes are flushed before any frees; the form before that fix let the frees go out first
  - it keeps the partition out of the start: boot.mount begins after local-fs.target (1608 > 1582, 1574 > 1541, 1673 > 1634 ms), start time unchanged (C4); its first unit had put the mount and its check before local-fs.target
  - 32 unit tests (os/tests/test_staged_entries.py on that branch): it removes nothing unless every live entry names an existing non-empty file and the two folders are shown to be different folders, nothing while an update is staged or a bootc command holds the repository's lock; a case-only rename of .conf is handled
  - P-clean: a planted empty entries.staged is gone at the next start and bootc works; with a real update staged it does nothing and the update runs after the restart
  - Open findings of the outside readers on round three, as they gave them (both outputs are with the coordinator):
  - first reader 3: an entry whose efi line names a file inside entries.staged passes its check, and that file is then deleted; the initrd line is not checked
  - first reader 5: being ordered before bootc-fetch-apply-updates, with its time limits, can delay that unit; the comments should say so
  - first reader 6: at shutdown it can overlap the partition's unmount, and JobTimeoutSec can cancel it before it runs
  - first reader 8: it reads only the first MiB of an entry; a dangling link as the marker is not handled
  - second reader 2: RemainAfterExit=no lets it run again during uptime
  - second reader 3: it holds the repository's lock exclusively across the open of /boot, which can stall bootc behind the automount
  - second reader 4: a mount that hangs leaves the unit failed (the system degraded); suggests a timeout around the open
  - second reader 8: staged() should use lstat, not stat
  - As a step of the update command, run before it stages and not as a unit at start, findings 5, 6, second 2, 3 and 4 go away by construction; 3, 8 and second 8 are in the program itself.
  - The marker for a failed exchange (both readers' first finding), for item (2) above. The sequence both gave:
  - a bootc command exchanges entries and entries.staged; its sync after the exchange fails with a write error (EIO) that clears; the command returns the error
  - the failed buffers are no longer dirty, so the error is spent: a later command's sync succeeds without writing them
  - that command (or the cleaner) removes entries.staged, which on the disk is still named entries: the live entries' clusters are freed in the FAT
  - a cut after that: the boot loader finds no entry, the machine does not start
  - fixes they proposed: a marker under /run written before an exchange and removed only after its sync succeeds, which makes every later command refuse until a restart (first reader); or exchanging back on a failed sync (second reader)
  - Also read in the kernel's source, not measured: a write error on the short directory entries an exchange rewrites is recorded on the block device, not on the file system, and is reported once to the first sync of the device, which may be another process's (the patch's header on base/bootc-sync).
- 2026-12-21T14:56Z Coordinator: one more refusal for the update command, from T308. The updater does not use /boot: it finds the EFI partition by its identifier and mounts it itself, so staging, the finalize and a rollback still write to a partition whose check timed out or left errors (measured by T308's agent: a switch wrote a 110 MB boot file and the entries there after a failed check).
  - So the update command, before it stages or goes back, reads the state of the partition's check in this start (the check's unit failed, or /boot cannot be mounted) and refuses with a plain message: the boot partition could not be checked at this start; restart, and if it happens again the disk needs attention. The automatic finalize at shutdown of an update staged earlier in the same start is the one case left: decide there whether the hold unit refuses too
- 2026-12-21T17:47Z Coordinator: from the reading of T262's round 2: with the real bootc, check what its helper processes do when rouge-update ends it (SIGTERM, then SIGKILL), since the staging's limit was tested with a stand-in; and a stop signal that arrives between the handlers and bootc's start
- 2026-12-21T23:56Z started
- 2026-12-22T00:06Z Agent at work (stage A, branch base/update-back). Read: rouge-update, updates.py, bootc 1.17.6 source for rollback, status, staging and finalize.
  - Findings from bootc's source: staging writes the new entry and the booted one (boot.rs 1821-1858), so the kept version after a later update is the one that ran, and the one left drops out at finalize. bootc rollback drops a staged update, and a second rollback reverts a queued one. A version the machine holds cannot be staged again (update.rs validate_update, do_upgrade).
  - /var and /etc are in memory on our image (systemd.volatile=state, transient /etc), so the record goes on the @machine subvolume, which both versions mount.
- 2026-12-22T00:25Z Commit 3ef772e2 on base/update-back ([skip ci]): rouge-update back, --again, --auto, status [--json]; the record on @machine; staging by the digest decided on; tests B1 to B6 (updates part B) and the self-test's table and paths.
  - Self-test: 83 T265 checks pass; grafted onto main's rouge-update they fail (39 failed before it stopped on a name main lacks). The check 'a stop asked just before the updater starts' was seen failing on this branch's first form (the check came before the stop handler's helper was made) and passes after.
- 2026-12-22T00:53Z Trial on the real updater (Mac VM, aarch64 image of main's run 50915238670, three sealed variants, a local registry):
  - back, restart, plain, --auto, --again (0.1 s, nothing downloaded), back again, a later version, bootc's own rollback noticed: all as designed.
  - After a going back the machine follows what the version gone back to followed (bootc keeps the name per version); the B tests now take every version from one tag.
  - A later version staged after going back: the one left loses its boot entry at the restart; its state folder stays until the next update's clean-up.
  - bootc's own 'Next boot' line is now hidden on back and --again (14f97202).
- 2026-12-22T00:53Z The updater stopped mid-staging (trials, real bootc 1.17.6):
  - SIGTERM: bootc has no handler and ends at once; rouge-update exits 0.1 to 0.2 s after its own SIGTERM; no bootc or skopeo left.
  - SIGKILL of rouge-update: bootc ends too (the parent-death signal rouge-update sets); SIGKILL of bootc: rouge-update says the update did not complete.
  - The repository's objects are written whole (O_TMPFILE then link) and its locks are flock, released at death: the next run stages normally (seen each time).
  - One loss: bootc removes the staged entry before it pulls; a stop after that drops a version already staged (seen) and leaves a stale /run/composefs/staged-deployment, which the finalize at shutdown ignores (no staged entry).
- 2026-12-22T00:54Z Run 50939454146: workflow updates, part B only, this branch's tests against main's image (base run 50929931264, which has main's rouge-update but not this stage's). It is the B tests' first run, expected to fail: main's command has no back.
- 2026-12-22T00:55Z Commit 3f75f91e pushed with [updates] [lint]: base run 50939693062 builds this branch's image and runs the updates suite with part B.
- 2026-12-22T01:55Z Run 50939454146 hung: an exit in the B tests' commands ended the console's shell (the trial had used SSH). Fixed in f9906a0e; the run against main's image again: 50948831201.
- 2026-12-22T02:17Z B1 to B6 seen failing against main's image (run 50948831201, this branch's tests, main's base run 50929931264): each fails on main's rouge-update (no back, --again, --auto or status; exit 2), while the test's own first updates and restarts pass. Next: the same tests on this branch's image (base run 50948750014).
- 2026-12-22T02:51Z Base run 50948750014 (this branch's image, [updates] [lint]): lint passes (self-test); updates B passes, all six: B4's --again took 0.5 s with 0 bytes received; B5 shows the one left unreferenced by bootc after the restart, A kept; B6 noticed. F and P pass; MS and I still running.
- 2026-12-22T02:58Z Base run 50948750014 ([updates] [lint]) green: lint, updates B, MS, I, F, P and the verdict.
  - Commit 60edfa3c (the stop's findings in staged()'s docstring) pushed with no job words: the full run for the merge.
- 2026-12-22T03:07Z Merged origin/main (ddd5c947, T320's CI cuts) into base/update-back: f64dc8b8, no conflict; rouge-update, lab-tag and ci-plan self-tests pass locally. Pushed with no job words: full run 50960196688 (replaces 50958722484).
- 2026-12-22T03:57Z Full run 50960196688 on f64dc8b8 (main merged in), no job words: success in 47.5 min. Every job green: images (x86_64, products, aarch64), lint on both, accounts, integrity and integrity-product, updates F, MS, I, P and B, and every verdict.
  - Stage A is done on base/update-back, ready for review and merge. Stage B has not been started.
- 2026-12-22T03:59Z Coordinator: stage A's report read. Its last full run (50960196688, on f64dc8b8, which holds main) passed every job, with the new part B1 to B6.
  - Both outside readings of the command are started (the command without its self-test, the unit and the timer; eight questions: the four rules over the state table, the record under power cuts and a missing mount, the order of record and updater, noticing, two runs at once, signals, input, messages).
  - My own read of the diff is next; the agent's choices where D185 is open (the record plain on the machine's subvolume, one version set aside at a time, staging by digest, 'back' allowed with an update staged) are mine to confirm or put to the owner
- 2026-12-22T04:08Z Coordinator: both outside readings of stage A are back and agree with my own read on the main points; a fix round is with the agent (ten rulings, one full run after).
  - The ones that matter: a record of a newer schema must be read (going back from a version with a newer record is the feature's own case);
  - the version set aside is closed only when a later version runs, and 'back' refuses to lead onto it;
  - a change of name only records and closes nothing;
  - an attempt at an update does not erase the last change that happened;
  - the record is written before the updater's rollback;
  - 'status' reads and nothing else (no lock held, no write).
  - Kept against one reader's advice: an unreadable record does not stop automatic updates, because the version set aside is always the one kept and the kept version is never taken by itself.
  - Declined: pinning on local transports, refusing on malformed updater output, sequences of rollbacks queued and cancelled by hand, a reason field (nothing can know it before the fallback at start-up exists)
- 2026-12-22T04:08Z Review round on stage A: rulings R1 to R10 from the coordinator. Each check written first and seen failing on f64dc8b8, then the fix.
- 2026-12-22T04:15Z Found while writing the review's checks: the self-test's total lost the T265 checks' failures (an augmented assignment read the count before they ran), so a failing T265 check printed FAILED but the lint job still passed. Fixed; the total now counts them.
- 2026-12-22T04:22Z Review round: checks for R1-R10 written first in the self-test; on stage A's code 37 of 49 failed (list in the report). Fixes in: all pass, self-test 0 failed. B5 changed: later version published as an index of two architectures; record closed only after it runs.
- 2026-12-22T04:25Z Review fixes committed and origin/main merged; self-tests pass (rouge-update, lab-tag, ci-plan). 4 base runs in progress: waiting 10 minutes before the full-run push (T424 rule).
- 2026-12-22T04:37Z Per the coordinator: main not merged for the fix round. Selective run [updates] [lint] on 6af3fd08: run 50973603258. The full run waits for main's kernel images (run 50971688714) and the spacing check.
- 2026-12-22T05:18Z Selective run 50973603258 on 6af3fd08: success (lint x86_64, updates F MS I B P). B1-B6 pass; B5 now serves the later version as an index of two architectures, the updater reports the platform manifest, the version left stays set aside and kept with back not offered until the restart, then closes as later.
- 2026-12-22T05:18Z Full-run push waits: main's run 50971688714 still builds both kernel images (Linux 7.4); checking every 10 minutes.
- 2026-12-22T05:19Z Coordinator: the fix round (6af3fd08) is read against the ten rulings: each is in, with its check (37 of the 49 new checks failed on the stage as it was). The record survives a newer schema; a name-only change records nothing; the version set aside stays so until a later one runs, and back refuses to lead onto it; the record is written before the updater's rollback and written back if it fails; status takes no lock and writes nothing. Its selective run is green (50973603258: lint, updates F MS I B P). One full run is left, after main's kernel is cached; then the merge, with the decision record's refinements, spec 31 and the notice of status --json to the apps coordinator
- 2026-12-22T05:40Z Merged origin/main (with Linux 7.4) for the full run; self-tests pass (rouge-update, lab-tag, ci-plan). Push waits for the containers run 50978105121 to end (or 05:56Z).
- 2026-12-22T05:53Z Containers run ended 05:53Z; full run pushed on 70f2f5c8 (merge of main): run 50985010089.
- 2026-12-22T06:46Z Full run 50985010089 on 70f2f5c8: success, 52.3 min, every job green; B1-B6 pass. Ready for the coordinator.
- 2026-12-22T06:50Z checked: The choice is built into the one update command that people, Settings and the timer use, with a test: update, go back, then every path a person can take ends where the choice says
- 2026-12-22T06:50Z checked: The guides name no bootc command for an ordinary person
- 2026-12-22T06:50Z Coordinator: the full run on the fix round is read (50985010089 on 70f2f5c8: every job green, 52.3 min; B1 to B6 pass in the job's own log). The first stage is merged to main.
  - The guide's ordinary sections name only rouge-update; bootc's commands are in one section headed for developers of the OS, each with the command of ours to use instead.
  - Recorded with the merge: D185 has a section on what is built and what the coordinator chose while building it; Q172 (a) is answered by it.
  - Left on this task, the second stage: nothing before the owner's answers on the report (Q129) and the error signature (Q172 b). Settings' warning is the apps' work, from status --json
- 2026-12-22T08:30Z Coordinator: no agent is at work here. The first stage is on main (8b889f27); its run there (50994435055) started late because it queued behind the run before it, and is in progress; I read it when it ends, then try back and --again on the lab PC. The second stage (the report, the error signature) does not start before the owner's answers (Q129, Q172 b)
- 2026-12-22T08:33Z Coordinator: main's run on the merge (50994435055 on 8b889f27) failed, and not in the update command: every updates job passed, B1 to B6 included; the one failure is G7 in the graphics job, 'a double-click selects one Japanese word': the test clicked before the new window had a place (listed with no position yet), a race of the test's own, seen once before on the resume branch and fixed there (it waits for a placed window). That fix is on main since bc56c706, so the next run (51011698480) covers this merge and the resume fix together. Not run again: the image of 8b889f27 is simply never published, the next one is
- 2026-12-22T09:54Z Coordinator: main's run with the rollback commands is read (51011698480 on bc56c706: every job green, B1 to B6 pass) and the lab PC runs that image (update staged in 5.7 s, one restart, no failed unit). 'rouge-update status' there: runs 1e6751c3, kept to go back to 0f4a8d37, follows rouge-dev:latest, nothing set aside.
  - 'back' and '--again' are not tried on the lab PC yet, on purpose: the kept version predates the commands, so '--again' could not be run from it. Tried when the next published image arrives and both versions hold them
- 2026-12-22T11:34Z Coordinator: not stalled. The lab PC's try of 'back' and '--again' waits for main's run on 2d1085a0 (51037532333, in progress): its image is the first that gives the machine two versions that both hold the commands. Stage B of this task waits on the owner (Q129, Q172 b)
- 2026-12-22T12:41Z Coordinator: going back and forward again tried on the lab PC (the real machine, RTX 5080), from main's published images, three restarts, no failed unit at any of them.
  - 'rouge-update back' said which version it returns to and that the one it leaves is set aside; after the restart the machine ran the earlier version.
  - A plain 'rouge-update' then installed nothing and said why in two lines, naming '--again'. That is the owner's first rule seen on hardware: the version gone back from is not installed again by itself.
  - 'rouge-update --again' brought it back with nothing downloaded; after the restart the machine ran it, nothing set aside.
  - Two things a person would trip on, both for later stages: every version reads '0.1', so only the digest tells them apart (the version scheme, T325), and after '--again' the status line says 'the version kept to go back to' for a version one is going forward to
- 2026-12-22T15:41Z Coordinator: nothing runs on this task now. Stage A is on main and was tried on the lab PC. Stage B (the going-back rules that need an order between versions, Q129 and Q172 b, and the status wording after --again) waits for T325 to merge: that branch changes the same command (versions shown, the same-files rule) and adds the helper that orders versions, which stage B builds on. T325's run is on its last job
- 2026-12-22T18:41Z blocked: Stage B waits for T325 (versions) to merge: it changes the same command and brings the helper that orders versions. T325 is green on its named jobs and waits for one full run, which waits for main's x86_64 job to refill the cache (T538)
- 2026-12-22T18:41Z blocked: Stage B waits for T325 (versions) to merge: it changes the same command and brings the helper that orders versions
- 2026-12-23T02:25Z unblocked
- 2026-12-23T02:26Z Coordinator: versions are on main (the merge of T325), so stage B is started with a delegated agent on its own branch (base/update-order): versions ordered where a rule needs an order (the automatic form never moves to an older version; a later version is later by number; an unversioned image ordered lowest), the status wording after --again, one new VM part. Not in it: the error signature, any report, Settings' side. My watch's quiet limit for this task is one hour
- 2026-12-23T02:26Z started
- 2026-12-23T02:26Z Stage B agent: started on branch base/update-order (from main ba4d095c). Reading rouge-update, rouge_version and the B tests before writing the state table.
- 2026-12-23T02:33Z Stage B agent: read the command, the version helper, the B tests and the updates workflow. Plan:
  - compare by version where a rule needs an order: the version that runs against what the name gives (older: not taken by either form; the same version under another digest: not taken unless both files digests are known and differ); closing a version set aside when a version later than it runs.
  - two images unversioned stay unordered (stage A's rule), so B1 to B6 keep their meaning.
  - status: after_restart and next_change added to --json; the text says what starts at the restart and what is kept after it.
  - B7 on part B's machine after B6, with relabeled images carrying made-up versions. Writing the state table in the self-test first.
- 2026-12-23T02:38Z Stage B agent: the state table is in the self-test (self_test_order, 58 checks plus a path against a model of bootc with versions). Grafted onto main's rouge-update, 48 of them fail; the 10 that pass are rows that keep stage A's behaviour on purpose (unversioned images, a name change only, the closing by a later version).
  - The code is in: decide orders by number (by_order), notice closes by number, back keeps an earlier version set aside in force when the one left is not later than it, status says what starts at the restart and what is kept after it. All the T265, review, T325 and new sections pass; the full self-test is next, then the VM part B7.
- 2026-12-23T02:41Z Stage B agent: part B7 written in os/tests/updates.py (after B6, same machine): follow moves to v20 (a version), v10 (older, not on the disk: --auto one line, by hand plain, nothing staged, no room), then v30 (later: staged, status says an update waits, runs after the restart). The three are copies of two and A with a made-up version label, made in the workflow (make-variant --label).
  - B4 also reads status between --again and the restart (the line seen on the lab PC). B7's logic dry-run against a fake machine passes; the VM run is next, on the branch.
- 2026-12-23T02:43Z Stage B agent: commit f3adea53 on base/update-order (signed), pushed with [updates] [lint]: base run 51230739641 (x86_64 image, products, lint x86_64, updates F MS I P B with B7).
  - Locally before the push: rouge-update self-test 290 ok, 0 failed; rouge_version self-test 0 failed; test_harness 40 tests OK; ci-plan self-test all passed. Waiting for the run (image about 45 min, then updates about 25).
- 2026-12-23T02:44Z Stage B agent: a consequence for the coordinator to rule on before any merge. lab/update.sh runs 'rouge-update --to <commit tag>' to put a branch's image on the lab PC. A branch commit's version counts the commits reachable from it, so it is usually lower than main's head that the lab runs: with stage B as briefed (by hand, an older version is never installed, --to included), that switch stages nothing, and lab/update.sh then says 'nothing staged' and exits 0.
  - Not changed by me (the brief: propose a way to take an older version by hand, do not build it). Options in my report: exempt --to a name other than the one followed from the older rule (one line), or a flag for it that lab/update.sh passes.
- 2026-12-23T02:47Z Stage B agent: waiting on base run 51230739641 (x86_64 image first). Meanwhile: specs/25-hardware-lab.md section 6 still says rouge-update does not order versions; a spec, so I propose its new sentence in my report instead of editing it.
- 2026-12-23T02:53Z Stage B agent: run 51230739641: plan done, the x86_64 image and the products image building since 02:43Z; the updates jobs start after the image (expected verdict near 04:00Z).
- 2026-12-23T03:05Z Stage B agent: 03:05Z, run 51230739641 still on the x86_64 image (22 min in, about 45 warm).
- 2026-12-23T03:17Z Stage B agent: 03:17Z, the x86_64 image job still running (34 min).
- 2026-12-23T03:26Z Stage B agent: 03:26Z, the x86_64 image is built; updates F, MS, I, P and B (with B7) are running; lint waits on the products image.
- 2026-12-23T03:38Z Stage B agent: 03:38Z, updates jobs and lint (x86_64) running.
- 2026-12-23T03:42Z Stage B agent: run 51230739641, updates B: B1 to B6 pass, and B4's new check passes (before the restart after --again, status says 'Kept to go back to: ours, after the restart' and 'At the next restart: two starts (installed again)'). B7 fails on one check of the test's own: the first --auto after v20 runs also writes the closing of the version set aside (one more line), so 'one line' counted 2. The rest of B7 passed: v10 refused by --auto and by hand with both numbers, no room, nothing staged; v30 staged and runs.
  - Fix in the test (the closing line not counted); the other jobs of the run are still going, so nothing is pushed until it ends.
- 2026-12-23T03:48Z Stage B agent: run 51230739641 ended: image, products, lint x86_64 (the self-test), updates F, MS, I, P pass; updates B fails on B7's line count alone (B1 to B6 and B4's new status check pass). Part B took 14.6 min with B7 (15.3 min before it, run 51011698480).
  - Commit d? (the test fix, [skip ci]) pushed; part B alone run again with the workflow updates, against this branch's image of run 51230739641: run 51241071936.
- 2026-12-23T03:49Z Stage B agent: (the test fix of the entry above is commit 5a18e6fd.)
- 2026-12-23T03:58Z Stage B agent: 03:58Z, part B (run 51241071936) running.
- 2026-12-23T04:09Z Stage B agent: 04:10Z, part B still running (about 15 min expected).
- 2026-12-23T04:10Z Stage B agent: part B run again with the workflow updates (run 51241071936, this branch's tests at 5a18e6fd on the image of base run 51230739641, which holds the same rouge-update): updates B success in 17.2 min, B1 to B7 all pass.
  - B7 as seen: v20 staged and runs (shown 1.20000101.20), a (set aside, unversioned) closed; v10: --auto 'not taken: 1.20000101.10 ... is older than the version this computer runs, 1.20000101.20', by hand the same plainly, exit 0, no room, nothing staged; v30 staged, status --json next_change update, after_restart running v30 kept v20; after the restart v30 runs.
  - The run's verdict job failed before reading any result: with one part named, download-artifact put the one report straight into parts/ and the merge step's cp found no folder (a fault of the workflow's verdict with a single part, not of the tests). Stage B's work is done; report to the coordinator.
- 2026-12-23T04:12Z Coordinator: stage B's branch is read (the updater's diff whole, and the VM test B7). The agent's seven choices: six confirmed as built; the seventh changed by my ruling, which is the coordinator's and not the owner's word: versions are put in order within the name the machine follows. A run by hand that names another image line (--to with a name other than the one followed) is a deliberate choice, and the numbers of two lines need not be comparable (a branch's count of commits against main's), so the order does not apply to it; everything by digest still does, and the command says plainly when what it takes is older by number. The automatic form, a plain run and --to the name already followed never take an older version.
  - Why it came up: the lab's update script moves a machine to a branch's image with --to, and a branch's version is usually lower than main's; as first built it would have staged nothing and the script would have read that as a pass.
  - Three follow-ups given to the agent: that ruling with its table rows and a check in B7; lab/update.sh stops non-zero when an image was named and nothing is staged; the updates workflow's verdict when one part is named (it failed before reading any result). The run before the merge is one combined full run with the desktop pin's branch
- 2026-12-23T04:12Z Stage B agent: the coordinator's three follow-ups started (--to another name not ordered by number, said when older; lab/update.sh stops when a named image stages nothing; the updates verdict with one part).
- 2026-12-23T04:13Z Stage B agent: follow-up 2 done in lab/update.sh: rouge-update's words and exit status are kept between two marker lines; when it failed, or staged nothing and did not say the machine already runs the image, the script prints its words, does nothing else and exits 2.
  - Played against a stand-in for lab/ssh.sh (fake bootc, rouge-update and ip, the real remote block run by bash): tag moved back (exit 2, words shown), already runs (exit 0 as before), the version kept (exit 2), rouge-update failing (exit 2; before, a failing remote ended in 'nothing staged' and exit 0 too), a branch named and staged (goes on to the finalize). Not run against the lab machine.
- 2026-12-23T04:18Z Stage B agent: follow-ups 1 and 3 written, with follow-up 2; commit 8a85f60c (signed) pushed with [updates] [lint]: base run 51245486222.
  - 1: --to another name not ordered by number (by_order only under the name followed); one sentence before staging when it is older; 12 rows in the self-test, 8 of them fail on the previous commit's command; B7 adds --to the version kept (stages nothing, back starts it) and --to v15 (older, staged, said), one staging and no restart.
  - 3: the verdict places a single report by its part.txt; played locally on both layouts. After this run, part B alone against its image, for the verdict.
  - Local: self-test 301 ok, 0 failed; test_harness OK; ci-plan all passed.
- 2026-12-23T04:27Z Stage B agent: 04:27Z, run 51245486222 building the x86_64 image.
- 2026-12-23T04:39Z Stage B agent: 04:39Z, run 51245486222 still on the image.
- 2026-12-23T04:48Z Stage B agent: 04:48Z, run 51245486222 still on the image (about 45 minutes warm).
- 2026-12-23T04:57Z Stage B agent: run 51245486222 green (image, products, lint with the self-test, updates MS P I F B, verdict); part B 14.9 min, B1 to B7 pass.
  - B7 on the VM: --to rouge-test:v20 (the version kept) stages nothing and says back starts it; --to rouge-test:v15 (1.20000101.15, older than 1.20000101.30 that runs) is staged after the sentence 'it is taken because it was named', both numbers in it. Part B's time 14.6 to 14.9 min against the earlier run: the two checks add a few seconds plus one staging, no restart.
  - Part B alone dispatched against that run for the one-part verdict: run 51251628462.
- 2026-12-23T05:03Z Coordinator: the follow-up commit (8a85f60c) is read, the updater's diff, the lab script and the workflow whole. It is my ruling as given: by_order applies only under the name followed; --to another name says in one sentence when what it takes is older and takes it; everything by digest unchanged. Run 51245486222 green (image, products, lint, updates P I MS F B with B7's two new checks, and the verdict job that had failed with one part named). The lab script was played against a stand-in only; it is tried on the lab PC after the merge.
  - The decision's text for this stage is written (D185, What is built), with the ruling marked as the orchestrator's and not the owner's word; the lab spec and the plan with it. Combined branch base/next-1223 = main + the desktop pin (T591) + this + the Mac VM tool (T519): one full run, 51252427430, then each lands as its own merge
- 2026-12-23T05:06Z Stage B agent: 05:06Z, part B alone (run 51251628462) running.
- 2026-12-23T05:18Z Stage B agent: 05:18Z, part B alone (run 51251628462) still running.
- 2026-12-23T05:18Z Stage B agent: follow-ups done. Part B alone (run 51251628462) green, and its verdict real: it merged the one report under parts/B and judged B1 to B7, all pass (before the fix, run 51241071936's verdict failed on the copy).
  - Branch base/update-order at 8a85f60c; no run without job words started; the run before the merge is the coordinator's.
- 2026-12-23T06:05Z Coordinator: the combined run 51252427430 is green on every job; going back's second stage lands on main as its own merge (f6714b56), D185 and the plan updated in it. Owed after main's run: lab/update.sh and the new status wording tried on the lab PC
- 2026-12-23T07:25Z Coordinator: the owner shares the lab PC with the Flatpak coordinator, in agreed slots (2026-12-23). First the machine takes main's image of run 51262368424
- 2026-12-23T07:27Z Coordinator: on the lab PC with 1.20261223.3401: the update took 53 s in all (84 MiB fetched in 5 s), and rouge-update status names the running version, the one kept to go back to and 'nothing changes' at the next restart
- 2026-12-23T13:30Z done
