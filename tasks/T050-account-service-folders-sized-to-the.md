---
id: T050
title: Account service: folders sized to the space set aside for them
status: in-progress
owner: accounts agent
area: os
created: 2026-12-17
updated: 2026-12-17T21:47Z
---

## Goal

Change the account service so that a user's folder is never larger than the disk space set aside for it (D155, specs/31-folders-and-free-space.md). A full disk then gives an ordinary 'disk full' error at the moment an app writes, and nothing is accepted and then lost. Branch base/accounts-space, in stages; the first stage alone removes the data loss.

## Done when

- [x] Stage 1: folders made and opened at a bounded size; a full disk gives 'disk full' at the write, nothing lost (new Part C)
- [ ] System reserve, and the free-space numbers the desktop will show
- [ ] Space divided between signed-in users; given back at sign-out within a time limit
- [x] Old sparse folders open and are brought under the rule
- [x] No account can reach another account's folder (D158), tested
- [ ] Full stress run passes; reviewed and merged to main; checked on the lab desktop

## Log

- 2026-12-17T02:16Z Stage 1 built and pushed: folders are made at a bounded size, given space only after it is set aside on disk, and mounted without discard. First CI run: with the disk full, a large write got 'disk full' at the write, the sign-out was clean, nothing was lost, three metadata-full rounds passed, no kernel errors; updates and integrity tests passed. The account tests failed on mistakes in the tests themselves (a name clash, a two-user case that freed nothing) and a reserve too large for the small test disk. Fixed, the reserve now capped at an eighth of the disk and sized from a measurement of the OS image (about 4 GB on disk); a test that one account cannot reach another's folder (D158) added. Second CI run in progress.
- 2026-12-17T02:28Z Second CI run: all account checks of Part O pass, including the new test that one account cannot list, open, create, rename or write anything in another's folder even after its owner sets every permission open and names the other account in an access list (D158). Disk use check passes: a folder holds its whole space while open and gives back about 900 MB when its user signs out. Stress tests still running.
- 2026-12-17T02:28Z checked: No account can reach another account's folder (D158), tested
- 2026-12-17T05:08Z Second CI run (base 49951895643): every check passed except one case of the disk-full stress test. With the disk full, writes again got 'disk full' at the write, sign-outs were clean, nothing was lost, three metadata-full rounds passed, no kernel errors, and the recovery key opened every folder. The failing case (two users, one signs out, the other should get its space) failed because the test filled the disk past the system reserve, so the service rightly took space back from both folders and had nothing to hand on. The test is fixed to fill only down to the reserve; third run started.
- 2026-12-17T06:41Z Third CI run (base 49981222720): every job passed except the account stress test's disk-full part, which ended in a test error, not a product failure. In it, all checks held: 'disk full' at the write, clean sign-outs, nothing lost, the second user got 256 MB back after the first signed out, three metadata-full rounds clean, recovery key opened every folder. The error: the test fills the disk, and the service, seeing the disk below its reserve, gave back about 1.1 GB from the open folders' unused space, so the test's own 'is the disk really full' check failed. The test now keeps filling until the disk stays full. Fourth run started.
- 2026-12-17T08:14Z Fourth CI run (base 49994145169): every test passed, the disk-full stress part included (disk full gives 'disk full' at the write, clean sign-out, nothing lost; the second user gets back what the first freed; three metadata-full rounds; recovery key works). The run was still marked failed only because the final summary step did not accept the new 'recorded only' check that lists places two accounts could both write (it found none that survive a restart). Summary step fixed; a fifth run is confirming a fully green result.
- 2026-12-17T08:14Z checked: Stage 1: folders made and opened at a bounded size; a full disk gives 'disk full' at the write, nothing lost (new Part C)
- 2026-12-17T08:14Z checked: Old sparse folders open and are brought under the rule
- 2026-12-17T08:15Z Note on the 'old sparse folders' item: so far tested on the build machine only (an old-format image opened, shrunk to what could be set aside, data intact), not yet in the test VM; a VM test of it is planned for a later stage.
- 2026-12-17T08:17Z Run 49994145169: both account test jobs passed; the summary step failed only because it accepted 'pass' and nothing else, and the new D158 check that lists places two accounts could both write is 'recorded' by design (it found none that survive a restart). Fixed by letting 'recorded' through, as was done before for an earlier recorded check. Merged the latest main (tests now run in three parallel jobs; Part C stays in the third) and pushed; a new run is checking the merged branch.
- 2026-12-17T10:13Z Run 50008574330 on the branch merged with main: every job and every verdict green (accounts O and the three short jobs, integrity, updates). Disk-full part: 'disk full' at the write, clean sign-out, nothing lost, second user got 256 MB back, metadata-full rounds clean, recovery key worked. Stage 1 is ready for review.
- 2026-12-17T21:39Z Second review of the space change (branch at a867dc5), by an independent reviewer that read only the code and the specs; the other provider's model refused the task through its content filter. The core order of grow and shrink was found sound, under crash and power cut too. Two findings block the merge, both confirmed by the coordinator in own.rs. (1) Sign-out waits for the space lock with no limit before its clock starts, and the shrink at sign-out ends in a sync with no limit, so the ceiling on when the folder's key leaves no longer holds: another user's slow shrink or failed sign-in can hold it up. (2) After a sign-out that fails once the folder was forgotten, shrunk and trimmed, the folder stays open, unwatched and with its free space punched out; the next sign-in sees it open and neither allocates nor watches it, so accepted writes can be lost on a full partition, which is the failure this change exists to prevent. Eight smaller findings (upgrade path, lock held by a folder that cannot shrink, creation outside the lock, checks at sign-in). Not merged; a fix agent takes the two blocking ones and the cheap ones
- 2026-12-17T21:47Z Fix agent started on review 2's findings 1 and 2: the sign-out no longer takes the space lock (the folder is forgotten under the state mutex alone); every resize of one folder is made under a lock of that folder's own, which the sign-out waits for at most its 10 s budget, else skips its shrink and trim; the shrink and trim run in a thread given up like the flush (no movement for 20 s, or 60 s), counted against the flush's ceiling. A sign-out that fails after that re-adopts the open folder (allocates its holes, watches it), and a sign-in that finds its folder open and unwatched does the same or refuses. Builds; unit tests pass; root tests on the build machine running.
