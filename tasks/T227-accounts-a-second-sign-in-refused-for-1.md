---
id: T227
title: Accounts: a second sign-in refused for 1 MiB not set aside (seen once on a 1 TB partition)
status: in-progress
owner: accounts agent
area: os
created: 2026-12-19
updated: 2026-12-19T01:19Z
---

## Goal

A fault in a brick that stands, seen once on 2026-12-18 while testing page sizes (T211), on the 4 KiB baseline, with main's image (e9240cf7) and main's test scripts, in a VM under QEMU with HVF on the Mac: test O29 (sign-in and sign-out stay quick on a 1 TB partition, T188). The first sign-in passed; the SECOND sign-in of the same account was refused by the account service with 'NoDiskSpace: 1 MiB of the folder of u29 (1037693 MiB) are not set aside on the partition; it is not opened'. The same test passed on the 16 KiB disk and passes in CI on x86_64. A user whose sign-in is refused cannot reach their files, so this is to be understood and fixed before more is built on accounts: it is probably in the step that sets space aside at sign-in after the sign-out shrink (the 64 MiB pieces and the climb, spec 31, D155), where 1 MiB short suggests a rounding or a race with the rebalance after sign-out. The evidence is kept: build/pages16k/accounts-4k/ (results.md, results.json, journal-O.log, serial-O.log) and accounts-4k.log.

## Done when

- [ ] The cause found from the evidence, or reproduced (the same disk recipe under QEMU on the Mac; aarch64, 4 KiB pages)
- [ ] Fixed, with a test that fails without the fix; the fix reviewed by an outside harness (a mistake here locks a user out or loses data)
- [ ] Said plainly whether a user could be locked out for good by it, or whether a retry signs in

## Log

- 2026-12-19T00:28Z started
- 2026-12-19T00:30Z started
- 2026-12-19T00:30Z Reading the evidence: the refusal is after_mount's final check (space.rs, the rule: every block of the mounted fs allocated), hole_bytes over [16 MiB, 16 MiB + 1037693 MiB) found a gap of at most 1 MiB, after the grow; the space lock is not held across after_mount.
- 2026-12-19T00:34Z Hypothesis from the code (to test in a VM): the gap is not a real hole. The loop device is buffered, so what the inner btrfs writes sits dirty in the image's page cache until a flush; FIEMAP (no SYNC flag) reports a dirty range inside a preallocated extent as DELALLOC|UNKNOWN, which holes() counts as not allocated. Candidate writer: the superblock mirror copies (inner 64 MiB and 256 GiB), written by the grow's commit without FUA and possibly after the post-flush of the primary copy; the mirror at 256 GiB lands in freshly preallocated space. 4 KiB counted, printed as div_ceil = 1 MiB. Making the VM (run 50328970116) to check.
- 2026-12-19T00:38Z Reproduced at the level of the check (root test on the build machine, kernel 7.2, btrfs): a 4 KiB page of zeros written into set-aside space of an image, not yet written back, is mapped DELALLOC|UNKNOWN by FIEMAP; the sign-in's check counted it as a hole and refused with the field message, word for word: 'NoDiskSpace: 1 MiB of the folder of t227 (256 MiB) are not set aside on the partition'. Fix drafted on base/t227: the rule's check maps with FIEMAP_FLAG_SYNC (written back first); a true hole, and a dirty page over a true hole until its write-back allocates it, are still refused. Next: the VM, to see which write is left dirty in the real sign-in.
- 2026-12-19T00:56Z Writer found in the VM (run 50328970116's TEST image, aarch64 4 KiB, 1 TB qcow2 under HVF), tracing the bios that reach the folder's loop device during a sign-in: the grow's commit ends with a preflush, the primary superblock with FUA (image offset 16 MiB + 64 KiB), then the two mirror copies (inner 64 MiB and inner 256 GiB, 4 KiB each) queued after it with no flush following. The loop device writes through the image's page cache, so those two pages can still be dirty when the check maps the image; the one at inner 256 GiB lies in space just preallocated by the sign-in, where btrfs maps a dirty page as DELALLOC|UNKNOWN: 4096 bytes counted, printed as div_ceil = 1 MiB. Whether loop's post-flush (an fsync of the image) runs after those two writes land is timing: a race, which fits 'once'. Not arithmetic, not the rebalance, not a different hole punching.
- 2026-12-19T01:10Z Pushed b011d667 to base/t227 (fix + root test a_page_not_yet_written_back_is_set_aside, which fails without the fix with the field's message and passes with it; the 23 space root tests pass on the build machine). Base run 50423308859 started. Retry: not locked out for good. The refused sign-in's close leaves the folder's fs grown (no shrink on that path), all of it set aside and written back by the unmount's flush; the next sign-in finds nothing to allocate or grow, so no grow commit, and its check passes unless the same race hits again; the flusher writes any dirty page back within about 30 s anyway. Meanwhile the closed image keeps the partition full (other users sign in with what they have, no growth) until the next sign-in and sign-out of that user.
- 2026-12-19T01:15Z Coordinator: read the fix (b011d667: the rule's check maps with FIEMAP_FLAG_SYNC; a root test that fails without it with the field's message). Sent to both outside harnesses while base run 50423308859 runs, with six questions: the diagnosis, a false pass, write-back errors, blocking or deadlock under the mounted folder, the callers left unsynced, the test
- 2026-12-19T01:19Z Unit tests on the build machine, as a normal user: the same 38 pass and the same 38 fail with the fix as without it. The failures come from the build machine's /etc/passwd, which already holds the IDs those tests use ('record: an ID the system uses'): this change does not touch them. Waiting on base run 50423308859.
