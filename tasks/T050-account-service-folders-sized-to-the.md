---
id: T050
title: Account service: folders sized to the space set aside for them
status: done
owner: accounts agent
area: os
created: 2026-12-17
updated: 2026-12-24T10:25Z
---

## Goal

Change the account service so that a user's folder is never larger than the disk space set aside for it (D155, specs/31-folders-and-free-space.md).

A full disk then gives an ordinary 'disk full' error at the moment an app writes, and nothing is accepted and then lost.

Branch base/accounts-space, in stages; the first stage alone removes the data loss.

## Choice

Account storage: the research you asked to wait for is back (spec 31, section 5b). What do we do with a person's folder at sign-out?

What was measured, on the lab PC (our kernel, NVMe):
- A folder that has been used for a while and is half full: at 10 GB, sign-out takes 0.5 to 3 s and writes up to 3.7 GB. At 100 GB it takes 4 to 10 s and writes 3 to 12 GB, and one sign-out in three gives nothing back.
- Even when it works, the folder keeps 2 to 4 GB more than its files need (7 GB or more at 100 GB). The trim this task first asked about would recover part of that.
- Most of the writing comes from sizes the service tries and btrfs refuses after it has already moved data.

Your idea, a limit by quota in place of resizing (nothing is moved):
- The refusal at write is clean.
- With our options as they are, the folder went read-only in 2 runs of 3. With two options changed it held in 12 runs of 12, as long as a margin of free space is kept.
- Freed space does not all return to the disk, so a watcher is still needed. When the margin is wrong, the failure is the one we built this to avoid: a read-only folder, an accepted write lost.

My lean: keep resizing and make it cheap, with three changes: the shrink reads where the data ends and picks a size that will be accepted; the full shrink at sign-out only when it gives room to someone (a second account, or an update waiting), otherwise only the empty end is cut, which moves nothing; the 5-second pass stops forcing a commit of the whole disk. No trim for now.

Not measured: folders of several hundred GB, months of real use, a power cut during a quota run.

1. Keep resizing and make it cheap (the three changes); no trim
2. The same, and keep testing the quota design in the background
3. Leave it all as it is for now
4. Move toward the quota design; test it until it can be trusted

## Answer

- 2026-12-23T05:05Z option 2: The same, and keep testing the quota design in the background; Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such).

## Done when

- [x] Stage 1: folders made and opened at a bounded size; a full disk gives 'disk full' at the write, nothing lost (new Part C)
- [x] System reserve, and the free-space numbers the desktop will show
- [x] Space divided between signed-in users; given back at sign-out within a time limit
- [x] Old sparse folders open and are brought under the rule
- [x] No account can reach another account's folder (D158), tested
- [x] Full stress run passes; reviewed and merged to main; checked on the lab desktop

## Log

- 2026-12-17T02:16Z Stage 1 built and pushed: folders are made at a bounded size, given space only after it is set aside on disk, and mounted without discard.
  - First CI run: with the disk full, a large write got 'disk full' at the write, the sign-out was clean, nothing was lost, three metadata-full rounds passed, no kernel errors;
  - updates and integrity tests passed. The account tests failed on mistakes in the tests themselves (a name clash, a two-user case that freed nothing) and a reserve too large for the small test disk.
  - Fixed, the reserve now capped at an eighth of the disk and sized from a measurement of the OS image (about 4 GB on disk); a test that one account cannot reach another's folder (D158) added.
  - Second CI run in progress.
- 2026-12-17T02:28Z Second CI run: all account checks of Part O pass, including the new test that one account cannot list, open, create, rename or write anything in another's folder even after its owner sets every permission open and names the other account in an access list (D158).
  - Disk use check passes: a folder holds its whole space while open and gives back about 900 MB when its user signs out. Stress tests still running.
- 2026-12-17T02:28Z checked: No account can reach another account's folder (D158), tested
- 2026-12-17T05:08Z Second CI run (base 49951895643): every check passed except one case of the disk-full stress test.
  - With the disk full, writes again got 'disk full' at the write, sign-outs were clean, nothing was lost, three metadata-full rounds passed, no kernel errors, and the recovery key opened every folder.
  - The failing case (two users, one signs out, the other should get its space) failed because the test filled the disk past the system reserve, so the service rightly took space back from both folders and had nothing to hand on.
  - The test is fixed to fill only down to the reserve; third run started.
- 2026-12-17T06:41Z Third CI run (base 49981222720): every job passed except the account stress test's disk-full part, which ended in a test error, not a product failure.
  - In it, all checks held: 'disk full' at the write, clean sign-outs, nothing lost, the second user got 256 MB back after the first signed out, three metadata-full rounds clean, recovery key opened every folder.
  - The error: the test fills the disk, and the service, seeing the disk below its reserve, gave back about 1.1 GB from the open folders' unused space, so the test's own 'is the disk really full' check failed.
  - The test now keeps filling until the disk stays full. Fourth run started.
- 2026-12-17T08:14Z Fourth CI run (base 49994145169): every test passed, the disk-full stress part included (disk full gives 'disk full' at the write, clean sign-out, nothing lost; the second user gets back what the first freed; three metadata-full rounds; recovery key works).
  - The run was still marked failed only because the final summary step did not accept the new 'recorded only' check that lists places two accounts could both write (it found none that survive a restart).
  - Summary step fixed; a fifth run is confirming a fully green result.
- 2026-12-17T08:14Z checked: Stage 1: folders made and opened at a bounded size; a full disk gives 'disk full' at the write, nothing lost (new Part C)
- 2026-12-17T08:14Z checked: Old sparse folders open and are brought under the rule
- 2026-12-17T08:15Z Note on the 'old sparse folders' item: so far tested on the build machine only (an old-format image opened, shrunk to what could be set aside, data intact), not yet in the test VM;
  - a VM test of it is planned for a later stage.
- 2026-12-17T08:17Z Run 49994145169: both account test jobs passed;
  - the summary step failed only because it accepted 'pass' and nothing else, and the new D158 check that lists places two accounts could both write is 'recorded' by design (it found none that survive a restart).
  - Fixed by letting 'recorded' through, as was done before for an earlier recorded check.
  - Merged the latest main (tests now run in three parallel jobs; Part C stays in the third) and pushed; a new run is checking the merged branch.
- 2026-12-17T10:13Z Run 50008574330 on the branch merged with main: every job and every verdict green (accounts O and the three short jobs, integrity, updates).
  - Disk-full part: 'disk full' at the write, clean sign-out, nothing lost, second user got 256 MB back, metadata-full rounds clean, recovery key worked. Stage 1 is ready for review.
- 2026-12-17T21:39Z Second review of the space change (branch at a867dc5), by an independent reviewer that read only the code and the specs; the other provider's model refused the task through its content filter.
  - The core order of grow and shrink was found sound, under crash and power cut too. Two findings block the merge, both confirmed by the coordinator in own.rs.
  - (1) Sign-out waits for the space lock with no limit before its clock starts, and the shrink at sign-out ends in a sync with no limit, so the ceiling on when the folder's key leaves no longer holds: another user's slow shrink or failed sign-in can hold it up.
  - (2) After a sign-out that fails once the folder was forgotten, shrunk and trimmed, the folder stays open, unwatched and with its free space punched out;
  - the next sign-in sees it open and neither allocates nor watches it, so accepted writes can be lost on a full partition, which is the failure this change exists to prevent.
  - Eight smaller findings (upgrade path, lock held by a folder that cannot shrink, creation outside the lock, checks at sign-in). Not merged; a fix agent takes the two blocking ones and the cheap ones
- 2026-12-17T21:47Z Fix agent started on review 2's findings 1 and 2: the sign-out no longer takes the space lock (the folder is forgotten under the state mutex alone);
  - every resize of one folder is made under a lock of that folder's own, which the sign-out waits for at most its 10 s budget, else skips its shrink and trim;
  - the shrink and trim run in a thread given up like the flush (no movement for 20 s, or 60 s), counted against the flush's ceiling.
  - A sign-out that fails after that re-adopts the open folder (allocates its holes, watches it), and a sign-in that finds its folder open and unwatched does the same or refuses.
  - Builds; unit tests pass; root tests on the build machine running.
- 2026-12-17T22:06Z Commit 0b8bf16 pushed to base/accounts-space (CI run 50169039257 started). Findings 1 and 2 fixed as logged above;
  - also 5 (creation under one hold of the space lock), 7 (superblock size bounded, the rule checked before attach) and the minors of 10. Checked on the build machine: unit tests 73 pass;
  - root tests space::root 7/7 (3 new) and folder:: 7/7 pass.
  - The two new must-fix tests fail with a867dc5's behaviour: with its sign-out sequence the sign-out waited 45.2 s for a held space lock; with its already-open branch the folder kept 1146 MiB of holes.
  - New guest check O28 (a test hook that can fail a step) runs in CI.
- 2026-12-17T23:31Z CI run 50169039257 on 0b8bf16: every job and verdict green (images, accounts O and short-1..3, integrity, updates).
  - New O28 passed: when the close failed, the folder stayed open and watched with rule_gap 0;
  - when the re-adoption also failed, the next sign-in found it open and allocated 181 MiB of holes again (rule_gap 0); the sign-out after that was clean.
  - O12 still passes. Ready for the coordinator's review; not marked done.
- 2026-12-17T23:32Z Fix for the two blocking findings received (commit 0b8bf16, run 50169039257 green in every job, with a new guest check O28 and three new unit tests that fail on the old code).
  - The coordinator read the new sign-out sequence.
  - One thing in it needs an answer before a merge:
  - the shrink and trim at sign-out now run in a thread that sign-out gives up on at a time limit while the thread keeps running, so what that thread can still do to the image after sign-out went on to close the folder, and after a later sign-in, must be shown safe.
  - A second independent review of the fix is running on exactly that. Not merged
- 2026-12-17T23:41Z Second independent review of the fix (0b8bf16) is back: the race it was asked about first is closed (the folder's lock covers every punch and trim, in every path), but it found a new blocking defect.
  - The thread that sign-out gives up on, and the rebalance's snapshots, keep file descriptors on the folder's own mount, so a folder that nobody else holds is closed by the path meant for held folders (detach, shut down, retire), where a commit that used to complete can be cut off.
  - Also: a re-adopted folder can later be closed without being forgotten.
  - Sent back to the fix agent with the direction to simplify sign-out (flush first, shrink only if the flush completed, nothing of ours left on the mount at unmount) and three tests that fail on 0b8bf16.
  - Not merged; a further review follows the next fix
- 2026-12-17T23:58Z Round 3 (review 3 of 0b8bf16): the sign-out is reordered and loses its give-up thread: forgotten, the folder's lock (at most 60 s), the close's own flush, then the shrink and trim only if the flush completed, then the service's descriptor dropped before the unmount.
  - The space manager keeps no folder's descriptor across steps; every close forgets its folder;
  - a sign-in and adopt take the folder's lock before the space lock; resizes and the trim go through the folder's descriptor.
  - New root tests for F1, F2, F3 pass here and fail on 0b8bf16 (F1, F2: the close took the held path, detached and retired with no holder; F3: still watched after its close).
- 2026-12-18T00:07Z Commit b41e34b (merged with main as 2c2a8d0) pushed; CI run 50189365296 started.
  - Checked on the build machine: unit tests 73 pass; space::root 10/10 (one run counted kernel log lines left by the deliberate held-path runs of the 0b8bf16 comparison; rerun clean); folder:: 7/7.
- 2026-12-18T00:47Z Waiting on CI run 50189365296: its image jobs have been in Build for over 50 minutes (freedesktop-sdk elements built from source, the known cache issue the coordinator described), not on this change.
- 2026-12-18T02:00Z CI run 50189365296 on b41e34b (merged with main): every job and verdict green; O12 and O28 pass. Round 3 ready for the coordinator's review; not marked done.
- 2026-12-18T02:01Z Third round received (b41e34b, merged with main as 2c2a8d0; run 50189365296 green in every job):
  - the give-up thread is gone, sign-out flushes first and shrinks only if the flush completed and the folder's lock was had, the space manager no longer keeps folder descriptors across steps, every close forgets its folder, lock order is now user, folder, space, state;
  - three new tests that fail on 0b8bf16. The coordinator read the new sign-out sequence.
  - Two points it wants answered before a merge, given to a third independent reviewer as questions: what is on the mount when sign-out could not get the folder's lock and closes anyway, and whether the trim at sign-out is bounded.
  - Not merged
- 2026-12-18T02:09Z Fourth independent review (of b41e34b) is back:
  - everything on the path where sign-out gets the folder's lock is sound (the punch, the lock order, descriptors gone after each step), but one blocking case is left, the one the coordinator had asked about:
  - when sign-out does not get the lock within 60 s it closes anyway, while a space-manager step still has its descriptor and its btrfs child on the mount, so the folder takes the held path again.
  - Also found: the service's own flush thread, once given up, is itself a holder (already so on main; spec 26 section 6.6 says otherwise), the trim and the resize child's reaping have no limit, reconcile adopts under a closing mark.
  - Sent back for a fourth round that starts from one written rule (the service unmounts a folder only when nothing of its own is on the mount) with a table of every place it opens something there, and derives the code from it.
  - Not merged
- 2026-12-18T02:28Z Round 4 under way: spec 26 'The locks' now states the rule (nothing of the service's on a folder's mount at its unmount) with a table of every place the service opens something there;
  - read in kernel 7.3.8 that a completed shrink is already committed by btrfs_shrink_device itself, so the shrink's commit is now START_SYNC/WAIT_SYNC, not a data syncfs;
  - leaving mark, lock wait as part of the flush, flush waited past the ceiling while nobody else holds the folder, readers on the image alone, bounded kill-wait, trim skipped for time, adopt refused under a closing mark, re-allocation after a failed close.
  - Root tests running.
- 2026-12-18T02:49Z Round 4 committed as 3f0657b, merged with main as bac3ad0, pushed; base run 50212379659 started.
  - Build machine: unit 73 pass; space::root 13/13; folder:: 7/7; cargo build plain and --features homed clean.
  - The four new root tests, adapted to b41e34b in a scratch worktree, all fail there: a real step (grow, program holding a descriptor) sent the sign-out to the held path after 60 s with holders 'none found';
  - a 12 s flush past a 200 ms window left /home/wa/user detached and the mapping busy 7.3 s; adopt watched a folder under its closing mark;
  - a failed sign-out left 1145 MiB of holes. On the new code: lock had in 0.05 s and the step killed; flush waited 12.6 s and the unmount plain.
  - The long-flush test uses the test partition mounted sync (slow, moving storage); a cgroup io.max throttle was tried and did not take (the io controller switched on for the try was switched off again).
- 2026-12-18T03:48Z Base run 50212379659 (bac3ad0): image jobs, accounts O (O12, O28), short-1, updates and integrity graphics/tamper passed;
  - accounts short-3 failed on one event, fail-d155-rule-broken in Part C's snapshot case with c1's rule_gap missing: my report change read a folder's numbers under its lock only by trying it, so a folder in a space-manager step showed as busy.
  - Fixed in 2ebf133 (the space and status requests wait for the folder's lock, at most 30 s); to push once this run has finished.
- 2026-12-18T03:57Z Base run 50212379659 completed: failure only in accounts short-3 (the report change, fixed in 2ebf133);
  - O12 PASS with the shipped service's sign-out shrink from 1056964608 to 268435456 bytes (through /proc/PID/fd/N, non-dumpable), O28 PASS with adopted_bytes 0 (the failed sign-out had allocated its holes again).
  - 2ebf133 merged with main as 6ba5a8a and pushed; base run 50220987057 started.
- 2026-12-18T05:05Z Base run 50220987057 (6ba5a8a, with the report fix 2ebf133): every job passed (images both arches, accounts O, short-1/2/3, updates, integrity, verdicts).
  - Round 4 ready for the coordinator's review; not marked done.
- 2026-12-18T05:07Z Round 4 (3f0657b, 2ebf133, merged with main as 6ba5a8a) green on base run 50220987057.
  - Three independent reviews started on it, none given the earlier findings: a reviewer of ours with the whole tree, Astra 6.3 at xhigh and Gemini Neon 4 at high on the service's source and the two spec extracts.
  - Not merged until they are read
- 2026-12-18T05:20Z Fifth review read (three independent readings: ours, Astra 6.3, Gemini Neon 4). All three found the same core problems in round 4: a shrink that outlives its timeout or a restart can be punched under;
  - the trim at sign-out leaves an open folder with holes while something may still write, and the repair after a failed close cannot be guaranteed;
  - the sign-out's wait for the service's own step can give up while the step is on the mount;
  - several places on the mount are outside the table (status, a cloned registration, the close after a failed sign-in); a failed or skipped flush can be reported clean.
  - Coordinator's conclusion: five rounds each found as much again,
  - so this round cuts machinery first (no trim of a folder anything can write to, no re-allocation after a failed close, no stall guessing for our own steps: the sign-out fails cleanly instead, a punch only after a shrink this call ran and with no exclusive operation reported by the kernel, one close protocol) and fixes what is left after.
  - One experiment owed first: whether a write into allocated space can still fail for lack of METADATA on the outer file system.
  - Not merged. Review in build/accounts-space-review/review-5.md (not tracked)
- 2026-12-18T05:23Z Review 5, Part 3 experiment (build machine, kernel 7.2, loop devices): outer btrfs 1.2 GB with a NOCOW image allocated in 1 MiB pieces (16 MiB header + 512 MiB), inner btrfs on it (plain loop, and dm-crypt plain aes-xts over the loop), nodiscard.
  - Outer filled: data 100 %, metadata until xattrs got ENOSPC (52.7 of 60 MiB used, the rest the global reserve), and an empty file could no longer be created on the outer.
  - Then into the inner: 200 MiB new + 100 MiB rewrite (plain), and 400 MiB new (crypt; the inner refused at 331 MiB with its own ENOSPC, at write()). fsync and syncfs returned 0;
  - after unmount, loop detach, drop_caches and remount every accepted byte read back identical (sha256); no btrfs, loop or I/O error in the kernel log.
  - No write was accepted and lost. Limit: one kernel, one workload; overwrites of whole 1 MiB prealloc pieces convert in place, partial ones split extents (both happened in the 331 MiB run).
- 2026-12-18T05:33Z The owner, 2026-12-18: "make sure to let me know if at some point you need me to make a call on the free space management for the account thing."
  - So any change to what D155 promises goes to the owner through the inbox before it is built: the result of the outer-metadata experiment if a write can be lost, the cost of removing the trim at sign-out if it is large, and whether sharing free space between signed-in users is cut
- 2026-12-18T05:35Z Round 5: merged origin/main; spec 26 section 10 rewritten first ("The cut", four rules).
  - Deleted: the sign-out trim, allocated_again, wait_moving, others_hold (statx on other processes' descriptors), mount_of, activity and the stall rule, Job::wait's past extension, the stray reaper and stderr threads.
  - Added: exclusive_op/quiet checks, one close protocol (folder::close_with), F1-F9 items. Unit tests 73 pass; root tests running.
- 2026-12-18T06:14Z Round 5 measurements: C1 cost (root test measure_trim_cost, 8 GiB partition, write 4 GiB, delete 3 GiB, sign out): with the trim (6ba5a8a code) 1116/1110 MiB still allocated after sign-out;
  - without it, after this round's shrink fixes (a commit before reading free space, ladder never below the target, empty-chunk removal via BTRFS_IOC_SYNC after an ENOSPC), 1957 MiB: about 840 MiB held until the next sign-in.
  - New root tests pass: a_close_never_runs_under_our_own_step, an_unreaped_program_holds_the_close_until_it_ends, an_operation_under_way_stops_resizes_punches_and_adoption,
  - a_long_flush_past_the_ceiling_fails_the_sign_out_cleanly, an_open_folder_never_has_holes, a_stop_between_pieces_ends_the_allocation_there.
  - Seen flaky on the build machine: a /dev/dm-0 node removed by udev under a new mapping (no_space_leaks_over_cycles), and a libcryptsetup keyring entry still listed right after a held close (kernel key GC is asynchronous);
  - both passed on rerun.
- 2026-12-18T06:39Z Round 5 committed (ddf9c74, merged with main as 7779113) and pushed to base/accounts-space.
  - The five new root tests that exercise the cut fail on 6ba5a8a (ported in a scratch worktree, since removed):
  - a_close_never_runs_under_our_own_step (old sign-out Ok past the ceiling), a_long_flush_past_the_ceiling_fails_the_sign_out_cleanly (old waited 119 s), an_open_folder_never_has_holes (old had holes before the unmount),
  - an_operation_under_way_stops_resizes_punches_and_adoption (old adopted under a running resize), an_unreaped_program_holds_the_close_until_it_ends (old closed with its program still alive).
  - On this round's code: unit 73 pass, space::root all pass (two seen flaky on the build machine's udev and dmesg ring, fixed in the tests), folder:: 7/7, builds clean. Waiting for the base run.
- 2026-12-18T07:44Z Base run 50241766627 on 7779113 (round 5): all jobs green. Round 5 ready for review.
- 2026-12-18T07:45Z Round 5 (ddf9c742, merged with main as 7779113) read by the coordinator; base run 50241766627 green.
  - The experiment owed: with the outer file system filled until it refused new files and attributes,
  - writes into the inner one (200 MiB new plus a 100 MiB rewrite; then 400 MiB new, refused by the inner file system itself at 331 MiB at write time) were all read back identical after a remount, with no kernel error:
  - no write accepted and then lost (one kernel, 7.2, one workload).
  - Removed: the trim, the re-allocation after a failed close, the stall rule, the stray list.
  - The cost of removing the trim, measured (write 4 GiB, delete 3 GiB, sign out): 1116 MiB still allocated with the trim, 1957 MiB without, so about 840 MiB kept by the closed folder until its next sign-in;
  - put to the owner. The background shrink of open folders stays (its steps now match the grow's).
  - Three independent reviews started (ours with the whole tree, Astra 6.3, Gemini Neon 4); not merged until they are read.
  - The leftover test mapping the agent reported on the build machine is gone (checked)
- 2026-12-18T07:45Z asked: Account storage, the one call for you from this round (work goes on meanwhile).
  - To stop the data-loss risks the reviews kept finding, I removed the trim at sign-out: space now returns to the disk only by shrinking the folder.
  - Measured cost on one case (write 4 GiB, delete 3 GiB, sign out): the signed-out folder keeps 1957 MiB on disk instead of 1116, so about 840 MiB more, until that user signs in again.
  - On a machine with one user this changes nothing in practice. With several users, each signed-out user can hold several hundred MiB that others and updates cannot use.
  - The other result: the feared hole in the design is not there (a write the folder accepted was never lost when the disk around it was full).
  - A safe trim is possible later: after the folder is closed, on a mount only the service has; it adds a step and a failure mode to every sign-out.
  - (1: Accept the cost now; build the safe trim later as its own task; 2: Build the safe trim before this lands; 3: Accept the cost for good; no trim)
- 2026-12-18T07:57Z Sixth review read (ours with the whole tree: 1 blocking, 3 should-fix; Astra 6.3: 11 blocking, 12 should-fix; Gemini Neon 4: 2 blocking, 7 should-fix).
  - Nobody faulted what the cut touched (the grow, the shrink's ordering, the wait for the folder's lock).
  - All three agree on a small set: the mapping still passes discards, so an outside fstrim could punch an open folder (no periodic trim is enabled in the image: checked);
  - the check for a holder in another namespace never matches (it looks for the mapping's device number where btrfs shows an anonymous one);
  - a flush that timed out leaves a thread of the service on the mount and the next close does not wait for it; a failed sign-out syncs the image under three locks.
  - Several of Astra's blocking findings need an actor the design never meant to cover (an administrator resizing by hand at the same moment; a helper surviving the service, which systemd's default already ends): the spec did not say so, and now will.
  - Coordinator's decision: this is the last round before the merge. It gets a written statement of what the guarantee assumes and ten fixes, most a few lines;
  - it merges on its green run and the coordinator's reading;
  - the rest becomes tasks (enforced metadata headroom on the outer disk, the space lock across a slow grow, shutdown against concurrent sign-ins, the safe trim, noatime) with a hardening pass before the first release.
  - Reason: six rounds each found as many again, nobody's data is on this system yet, main still has the weakness this removes, and other work waits behind the branch.
  - Review in build/accounts-space-review/review-6.md (not tracked)
- 2026-12-18T07:57Z Round 6 started: review-6 read; merged origin/main.
- 2026-12-18T08:03Z Round 6: items 1 (no discards; adopt refuses a mapping that passes them), 2 (flush threads counted per folder, slot waited for, held path shut down/retire/wait/unmount), 4 (rewatch without walk or sync, retried by the space loop), 5, 6, parts of 8 written;
  - tests next.
- 2026-12-18T08:08Z Round 6 tests: new root tests pass (no_trim_reaches_an_open_folder; each_check_of_rule_3_stops_the_punch; a_flush_past_the_ceiling_with_a_holder_elsewhere_takes_the_held_path: holder found, mapping retired in 7.7 s).
  - Removing each rule-3 check (resize, commit, punch) makes the rule-3 test fail. Unit tests 76 pass.
- 2026-12-18T08:18Z Round 6: spec 26 section 10 'What is assumed' (A1-A5) and the spec/comment fixes written;
  - root suites: space::root 21/21 (the old-sparse-image test rerun after its image is punched directly), folder:: 7/7, unit 76; builds with only earlier warnings.
  - Committed cae38dc6, merged with main as 02e2fef3, pushed.
- 2026-12-18T09:06Z Round 6: base run 50255460272 on 02e2fef3 completed success. Ready for the coordinator's reading.
- 2026-12-18T09:08Z Merged into main by the coordinator (822bee3b) after reading the last round's diff (the mapping opened with no discard flag; flush threads counted per folder and never unmounted under; holders matched on the parsed mount source; the unit's KillMode written out)
  - and its run (50255460272, green in every job, 45.9 min).
  - No further outside review before the merge, as said; what the sixth review listed and this round did not take is T178, with an outside review before the first release.
  - D155's record has an As built section. Still open here: the owner's answer on the trim's cost, the full (not short) stress run, and the check on the lab machine
- 2026-12-18T09:08Z checked: System reserve, and the free-space numbers the desktop will show
- 2026-12-18T09:08Z checked: Space divided between signed-in users; given back at sign-out within a time limit
- 2026-12-18T09:09Z Branch base/accounts-space deleted on GitHub (it had no commit main lacks) with its three cache entries (4.7 GB) and its worktree
- 2026-12-18T09:57Z Main's run on the merge (50263194855): every job green except accounts O, which failed in the Flatpak test F5 alone (a sub-sandbox that left no file; see T091).
  - The storage tests of that job and of short-1 to short-3 passed. The failed job is started again
- 2026-12-18T10:02Z Lab check by the coordinator on the x86_64 test machine (1 TB NVMe, lab image from the merge; update 97 MiB in 6 s, back after 56 s, 0 failed units).
  - Works: account made (6.9 s), signed in, the folder sized to the free space above the 4 GiB reserve (944 GiB), fstrim on the open folder refused (not supported), 4 GiB written and deleted and 1 GiB kept,
  - sign-out closed in 4.5 s with the folder shrunk from 944 GiB to 1.3 GiB in 0.9 s and the image at 1288 MiB on disk, the kept file identical after signing in again, wipe in 0.02 s, no kernel error, account removed and the machine left as found.
  - FOUND, a fault a small test disk cannot show: sign-in takes 12.7 s, of which 11.3 s is setting the space aside, because the image is allocated in 1 MiB pieces (about 965,000 calls on this disk; one call for 900 GiB takes 0.15 s there).
  - Also seen: right after sign-in the service reports the machine below its reserve (2.1 GiB free against 4 GiB) until the next rebalance;
  - the rebalance shrank the folder by 2 GiB and grew it back 10 s later during the write; the sign-out's deactivate step takes 3.4 s.
  - Made a task of its own. Results in build/lab/results/space-20261218 (not tracked)
- 2026-12-18T12:39Z The slow sign-in found here on the lab machine is fixed and measured there again (T188): 1.4 s against 12.7 s
- 2026-12-18T13:43Z Checked on the lab machine with the two fixes of T188 in: sign-in 1.3 s, sign-out under half a second, a closed folder at what it uses plus about 1.3 GiB.
  - Still open here: the owner's answer on the trim's cost, and the full (not short) stress run
- 2026-12-18T13:44Z Full stress run started by the coordinator on main's image with both T188 fixes in (accounts run 50307769052, mode full, on the artifacts of base run 50299335904)
- 2026-12-18T15:21Z Full stress run 50307769052 (main's image with both T188 fixes):
  - every part passed at full counts (A, the three B parts, D 200/200, E 100/100, F, O, the two P-kill and three P-power jobs) except Part C, whose round 12 of 25 was counted as failed by a fault of the test:
  - the folder was already full, creating the fill file returned ENOSPC (allowed), and the test then failed on removing a file that was never made.
  - Nothing was wrong in the folder: not read-only, no kernel message, the sync passed. Test corrected on main (7a0336f7); parts CDE started again at full counts (run 50325519871)
- 2026-12-18T16:00Z Parts C, D and E passed at full counts in the rerun (run 50325519871, job accounts CDE: C 25 of 25 rounds with the partition's metadata full and no failed round, D 200/200, E 100/100; the corrected test met a folder that refused to create the fill file 14 times and went on).
  - With run 50307769052, every part of the full stress test has now passed on main's image with both T188 fixes.
  - The rerun's verdict job is red for a fault of the workflow (it did not find a single job's results file), corrected on main.
  - Left open here: the owner's answer on the trim's cost, and the check on the lab desktop with a signed-in session (the account service's own lab checks are done: T188's log)
- 2026-12-22T07:47Z reworded: Account storage: when a signed-out person's folder holds more disk than its files need, do we build the step that gives it back? Background. Each person's folder is one large encrypted file on the disk, with its own file system inside. When the person deletes files, the space is free inside their folder, but the large file does not get smaller by itself. What gives space back today: at sign-out the service shrinks the folder and cuts off the end of the large file, within a time limit. That is safe, and it is on main since 2026-12-18. What was removed: a second step, the trim, which also gave back the free space in the middle of the large file. Five reviews in a row found ways it could lose data, so it was taken out. What it costs. A signed-out folder keeps somewhat more disk than its files need, until that person signs in again. Measured once (write 4 GiB, delete 3 GiB, sign out): 1957 MiB kept instead of 1116, so about 840 MiB more. Who notices. With one person on the machine: nobody. With several: each signed-out person can hold a few hundred MiB that the others cannot use. The step can be built safely later (done after the folder is closed, where only the service can reach it). It adds a step, and a way to fail, to every sign-out. Lean: 1. It matters only on machines shared by several people, so it can wait behind the bricks. (1: Live with it for now; the safe trim is a task for later; 2: Live with it for good; no trim; 3: Build the safe trim now, before other work)
- 2026-12-22T08:01Z unblocked
- 2026-12-22T08:01Z Coordinator: the owner, 2026-12-21, after asking how the resizing works and what it costs: 'Ok. Let's wait to see what the research shows then. Mark the task in progress for now and put it back in my inbox when you have more info.'
  - So the question on the trim is withdrawn from the inbox until T452 has its measurements (what resizing costs on an aged folder; whether a limit by quota could replace it; whether the 5-second loop can go). It is asked again then, with the numbers
- 2026-12-22T08:01Z answered: Ok. Let's wait to see what the research shows then. Mark the task in progress for now and put it back in my inbox when you have more info.
- 2026-12-22T09:41Z Coordinator: not stalled. Nobody works on this task now: it waits for the research of T452 (in progress, three experiments), and goes back to the owner's inbox with its numbers, as the owner asked
- 2026-12-22T10:14Z asked: Account storage: the research you asked to wait for is back (spec 31, section 5b). What do we do with a person's folder at sign-out? What was measured, on the lab PC (our kernel, NVMe): - A folder that has been used for a while and is half full: at 10 GB, sign-out takes 0.5 to 3 s and writes up to 3.7 GB. At 100 GB it takes 4 to 10 s and writes 3 to 12 GB, and one sign-out in three gives nothing back. - Even when it works, the folder keeps 2 to 4 GB more than its files need (7 GB or more at 100 GB). The trim this task first asked about would recover part of that. - Most of the writing comes from sizes the service tries and btrfs refuses after it has already moved data. Your idea, a limit by quota in place of resizing (nothing is moved): - The refusal at write is clean. - With our options as they are, the folder went read-only in 2 runs of 3. With two options changed it held in 12 runs of 12, as long as a margin of free space is kept. - Freed space does not all return to the disk, so a watcher is still needed. When the margin is wrong, the failure is the one we built this to avoid: a read-only folder, an accepted write lost. My lean: keep resizing and make it cheap, with three changes: the shrink reads where the data ends and picks a size that will be accepted; the full shrink at sign-out only when it gives room to someone (a second account, or an update waiting), otherwise only the empty end is cut, which moves nothing; the 5-second pass stops forcing a commit of the whole disk. No trim for now. Not measured: folders of several hundred GB, months of real use, a power cut during a quota run. (1: Keep resizing and make it cheap (the three changes); no trim; 2: The same, and keep testing the quota design in the background; 3: Leave it all as it is for now; 4: Move toward the quota design; test it until it can be trusted)
- 2026-12-23T05:05Z answered: option 2 (The same, and keep testing the quota design in the background); Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such).
- 2026-12-23T05:06Z Coordinator: the owner's answer of 2026-12-23 is recorded as decision D404, which refines D155: the resizing is kept and made cheap by the three changes, giving space back runs after the sign-out has answered, and the limit-by-quota design keeps being tested in the background. No trim.
  - The owner's addition, in their words: 'Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such).'
  - The work is two new tasks: T617 (the changes; its design first, since a folder that is still open after the screen says signed out changes what a sign-out promises) and T618 (the quota design's tests). Both are placed in the plan. What stays open on this task is its last item: the full stress run
- 2026-12-24T10:25Z checked: Full stress run passes; reviewed and merged to main; checked on the lab desktop
- 2026-12-24T10:25Z done

## Result

Every account's folder has its share of the space, and gives it back at sign-out. On main since T617 landed.
  - The account jobs, the ones with sudden stops included, are green on main's last full run (51550102608), and the test PC has run it daily.
  - What went on from here has its own tasks: the cheap giving back (T617, done) and the trial of limits by quota (T618).
