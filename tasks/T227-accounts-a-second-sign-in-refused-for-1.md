---
id: T227
title: Accounts: a second sign-in refused for 1 MiB not set aside (seen once on a 1 TB partition)
status: done
owner: accounts agent
area: os
created: 2026-12-19
updated: 2026-12-19T04:48Z
---

## Goal

A fault in a brick that stands, seen once on 2026-12-18 while testing page sizes (T211), on the 4 KiB baseline, with main's image (e9240cf7) and main's test scripts, in a VM under QEMU with HVF on the Mac: test O29 (sign-in and sign-out stay quick on a 1 TB partition, T188).

The first sign-in passed; the SECOND sign-in of the same account was refused by the account service with 'NoDiskSpace: 1 MiB of the folder of u29 (1037693 MiB) are not set aside on the partition; it is not opened'.

The same test passed on the 16 KiB disk and passes in CI on x86_64.

A user whose sign-in is refused cannot reach their files, so this is to be understood and fixed before more is built on accounts:

it is probably in the step that sets space aside at sign-in after the sign-out shrink (the 64 MiB pieces and the climb, spec 31, D155), where 1 MiB short suggests a rounding or a race with the rebalance after sign-out.

The evidence is kept: build/pages16k/accounts-4k/ (results.md, results.json, journal-O.log, serial-O.log) and accounts-4k.log.

## Done when

- [x] The cause found from the evidence, or reproduced (the same disk recipe under QEMU on the Mac; aarch64, 4 KiB pages)
- [x] Fixed, with a test that fails without the fix; the fix reviewed by an outside harness (a mistake here locks a user out or loses data)
- [x] Said plainly whether a user could be locked out for good by it, or whether a retry signs in

## Log

- 2026-12-19T00:28Z started
- 2026-12-19T00:30Z started
- 2026-12-19T00:30Z Reading the evidence: the refusal is after_mount's final check (space.rs, the rule: every block of the mounted fs allocated), hole_bytes over [16 MiB, 16 MiB + 1037693 MiB) found a gap of at most 1 MiB, after the grow;
  - the space lock is not held across after_mount.
- 2026-12-19T00:34Z Hypothesis from the code (to test in a VM): the gap is not a real hole. The loop device is buffered, so what the inner btrfs writes sits dirty in the image's page cache until a flush;
  - FIEMAP (no SYNC flag) reports a dirty range inside a preallocated extent as DELALLOC|UNKNOWN, which holes() counts as not allocated.
  - Candidate writer: the superblock mirror copies (inner 64 MiB and 256 GiB), written by the grow's commit without FUA and possibly after the post-flush of the primary copy;
  - the mirror at 256 GiB lands in freshly preallocated space. 4 KiB counted, printed as div_ceil = 1 MiB.
  - Making the VM (run 50328970116) to check.
- 2026-12-19T00:38Z Reproduced at the level of the check (root test on the build machine, kernel 7.2, btrfs): a 4 KiB page of zeros written into set-aside space of an image, not yet written back, is mapped DELALLOC|UNKNOWN by FIEMAP;
  - the sign-in's check counted it as a hole and refused with the field message, word for word: 'NoDiskSpace: 1 MiB of the folder of t227 (256 MiB) are not set aside on the partition'.
  - Fix drafted on base/t227: the rule's check maps with FIEMAP_FLAG_SYNC (written back first); a true hole, and a dirty page over a true hole until its write-back allocates it, are still refused.
  - Next: the VM, to see which write is left dirty in the real sign-in.
- 2026-12-19T00:56Z Writer found in the VM (run 50328970116's TEST image, aarch64 4 KiB, 1 TB qcow2 under HVF), tracing the bios that reach the folder's loop device during a sign-in:
  - the grow's commit ends with a preflush, the primary superblock with FUA (image offset 16 MiB + 64 KiB), then the two mirror copies (inner 64 MiB and inner 256 GiB, 4 KiB each) queued after it with no flush following.
  - The loop device writes through the image's page cache, so those two pages can still be dirty when the check maps the image;
  - the one at inner 256 GiB lies in space just preallocated by the sign-in, where btrfs maps a dirty page as DELALLOC|UNKNOWN: 4096 bytes counted, printed as div_ceil = 1 MiB.
  - Whether loop's post-flush (an fsync of the image) runs after those two writes land is timing: a race, which fits 'once'. Not arithmetic, not the rebalance, not a different hole punching.
- 2026-12-19T01:10Z Pushed b011d667 to base/t227 (fix + root test a_page_not_yet_written_back_is_set_aside, which fails without the fix with the field's message and passes with it; the 23 space root tests pass on the build machine).
  - Base run 50423308859 started. Retry: not locked out for good.
  - The refused sign-in's close leaves the folder's fs grown (no shrink on that path), all of it set aside and written back by the unmount's flush;
  - the next sign-in finds nothing to allocate or grow, so no grow commit, and its check passes unless the same race hits again; the flusher writes any dirty page back within about 30 s anyway.
  - Meanwhile the closed image keeps the partition full (other users sign in with what they have, no growth) until the next sign-in and sign-out of that user.
- 2026-12-19T01:15Z Coordinator: read the fix (b011d667: the rule's check maps with FIEMAP_FLAG_SYNC; a root test that fails without it with the field's message).
  - Sent to both outside harnesses while base run 50423308859 runs, with six questions: the diagnosis, a false pass, write-back errors, blocking or deadlock under the mounted folder, the callers left unsynced, the test
- 2026-12-19T01:19Z Unit tests on the build machine, as a normal user: the same 38 pass and the same 38 fail with the fix as without it.
  - The failures come from the build machine's /etc/passwd, which already holds the IDs those tests use ('record: an ID the system uses'): this change does not touch them. Waiting on base run 50423308859.
- 2026-12-19T01:21Z Both outside reviews are in (kept under build/t227/reviews in the main checkout).
  - Neither found a way the fix lets a true hole pass, and both confirm the diagnosis and the handling of write-back errors.
  - What they found, for the next round:
  - (1) Neon: the checks before the mount still map unsynced, and a close that neither shrinks nor punches may leave the last superblock copies dirty (the loop device's release does not sync its backing file, by its reading),
  - so a sign-in soon after a sign-out on a nearly full partition can be refused the same way;
  - to verify.
  - (2) Both: the synced map runs for every batch of 512 extents, each a write-back of the whole image, under the folder's lock, and the status request that PAM's account step makes on every check goes through it: a busy folder could stall those checks and a sign-out.
  - (3) Both: adopt on an open folder maps unsynced: redundant allocation and a wrong count, not unsafe.
  - (4) Neon: a page dirtied between the write-back and the map is still counted (a false refusal, never a false pass).
  - (5) Both: four test assertions on mounted images use the unsynced map and can fail the same way; the new test lacks the no-copy-on-write attribute and a multi-batch case.
  - (6) Older, not from this change, both: a snapshot or reflink of an open image is only warned about. Back to the agent
- 2026-12-19T01:22Z Coordinator's round after the two outside reviews (build/t227/reviews): reading both;
  - first measuring Neon's finding 1 in the VM (are the last superblock copies left dirty in the image after a close with no shrink?).
- 2026-12-19T01:32Z Neon 1 measured in the VM: three closes with no shrink and no punch (ROUGE_ACCOUNTS_SHRINK_SECONDS=0, folder at 1 TB), checked right after the close and 2 s later:
  - no dirty page in the image (cachestat, the whole file and each of the three superblock copies) and nothing DELALLOC/UNKNOWN in the unsynced map.
  - Reading: each commit begins with a preflush, which is an fsync of the image through the loop device, so an earlier commit's mirror copies are written back by the next one.
  - The last commit's copies land in a page written back before, which maps as an extent whether dirty or not. A close can only leave a pending page if its final commit were the first to write that page.
  - So the case is not seen, and not reachable in this way as far as I can read. The design below covers before_mount anyway.
  - New design (coordinator's lean): gap_map tells holes (no extent) from pending (DELALLOC/UNKNOWN), with the first offset of each;
  - decided_gap maps unsynced, and only if something is pending writes back (FIEMAP_FLAG_SYNC on the walk's first call only) and maps again, at most 3 times; what is still pending counts.
  - It is used by before_mount's holes_now, the check after the mount (which also logs the unrounded bytes and offsets) and adopt (which allocates nothing when nothing is missing).
  - The report forces nothing: rule_gap is the holes, and a new rule_pending is the pending bytes.
  - VM with the new binary: six O29-style rounds pass, and 'space' with 40 MiB of unwritten data answered in 0.16 s with rule_gap 0 and rule_pending 40501248.
- 2026-12-19T01:43Z Pushed e7c4af5d (with main merged in at ca1005a2): the holes/pending design. The new test passes.
  - All 23 space root tests pass when run one at a time.
  - In two full-suite runs, a different test failed once each and then passed 3 to 6 times when rerun alone: no_space_leaks_over_cycles (a sign-in failed; that run's message was not kept) and a_sign_out_during_a_real_step (mkfs found no /dev/dm-0, a device-node race at creation).
  - The space unit tests pass. The old run 50423308859 is replaced by the push.
- 2026-12-19T01:45Z Coordinator asked for the two root tests that failed once each to be explained.
  - Running 4 full passes of space::root with the fix (e7c4af5d) and 4 with main (ce4003c8), alternating, each through the shared lock, all output kept (build/t227/passes/).
  - Note: the build machine's kernel is OrbStack's 7.2, not ours.
- 2026-12-19T01:51Z Second outside reviews in (build/t227/reviews/astra2.txt, neon2.txt): neither finds a false pass in e7c4af5d, both would merge with follow-ups.
  - Sent to the agent as the last round: tests that read rule_gap alone must also see rule_pending at 0;
  - adopt allocates only for true holes (a continuous writer could leave something pending on every pass and send it into a redundant allocation that can fail on a full partition);
  - before the mount, pending that survives three write-backs is refused plainly instead of planned around; small deterministic tests of the accounting;
  - two comments made exact. Left out of this change: a redundant walk in before_mount when nothing is missing
- 2026-12-19T02:08Z Repeated full passes of the space root tests on the build machine (OrbStack kernel 7.2, not ours), 4 with the fix (e7c4af5d) and 4 with main (ce4003c8), alternating, all output kept in build/t227/passes/.
  - Fix: 3 clean passes; pass 1 had 2 failures (a_rebalance_elsewhere..., a_slow_shrink...), both 'mkfs.btrfs ... /dev/dm-0: No such file or directory'.
  - Main: 2 clean passes; 2 failures, no_trim_reaches_an_open_folder and no_space_leaks_over_cycles, both 'mount /dev/dm-0 ...: No such file or directory'.
  - Every failure on either side is the same fault: the /dev/dm-0 node the tests make with mknod (OrbStack has no udev) vanishes between being made and being used.
  - It is an older fault of the test harness on this machine and shows on main too, including in no_space_leaks_over_cycles.
  - No sign-in was refused by the new check in any pass: the only 'not opened' lines are the new test's deliberate refusals.
- 2026-12-19T02:15Z Pushed 195689d0 with main merged in (7d5a24ad): the last review round. adopt allocates only over true holes. before_mount refuses with Busy when something is still pending with nothing mounted.
  - Tally and decide have unit tests (both pass). The btrfs test asserts the old check's count and tolerates write-back timing.
  - O12, O28 and rule_holds require rule_pending 0 after a sync. Two full passes of the space root tests on this code: 23 of 23 both times.
  - Base run 50430372282 started; 50426981738 was replaced by the push.
- 2026-12-19T02:16Z Coordinator: read the last round (195689d0): adopt allocates only for true holes and logs what is pending;
  - before the mount, pending that survives three write-backs is refused as Busy with the counts in the journal;
  - the accounting and the three-tries policy are split from the kernel call, each with a deterministic test; the tests that claimed complete allocation now require rule_pending at 0 after a sync.
  - The two logic changes are a few lines each: no third outside reading. The agent's repeated passes: no refusal from the new check in any pass, on its branch or on main's code;
  - every failure was the hand-made device node vanishing on the build machine, on main as well (T233). Merge waits for base run 50430372282
- 2026-12-19T03:47Z Coordinator: run 50430372282 on the final code: the x86_64 image, lint, integrity (six parts), updates and accounts (part O with O12, O28, O29 under the stricter checks, and the three short parts) all passed.
  - The arm64 image job is still building after 90 minutes for a reason that is not this change: it rebuilds freedesktop-sdk's 71 unserved elements (T228). Merge when it ends
- 2026-12-19T04:48Z checked: The cause found from the evidence, or reproduced (the same disk recipe under QEMU on the Mac; aarch64, 4 KiB pages)
- 2026-12-19T04:48Z checked: Fixed, with a test that fails without the fix; the fix reviewed by an outside harness (a mistake here locks a user out or loses data)
- 2026-12-19T04:48Z checked: Said plainly whether a user could be locked out for good by it, or whether a retry signs in
- 2026-12-19T04:48Z Coordinator: run 50430372282 green on the final code, every job (the arm64 image job took 148 minutes for the cache reason of T228, not this change).
  - Merged to main with the line in spec 26 section 10. The original failure could not be made to happen on demand: the cause rests on the trace and on a test that reproduces the message.
  - No lock-out: a retry signs in. Left for later: a redundant walk of the image before the mount; a snapshot of an open image is only warned about (older than this change)
- 2026-12-19T04:48Z done
