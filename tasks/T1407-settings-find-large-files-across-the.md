---
id: T1407
title: Settings — Find large files across the account’s own nested folders
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-26T21:05Z
blocked: The nested reader remains on hold. The in-memory ranking cannot establish coverage of actual folders, the identities of files or the handoff to Files. Both checks remain open.
parent: T1129
---

## Goal

T1398 measured one generated directory. A person needs the largest files across their folders, even when some subfolders cannot be read. Keep the live disk breakdown available while this request runs.

Build the smallest reusable nonvisual reader from existing public facilities if possible. Stay in the active account’s user files, preserve exact names and identities, and never follow links or count an alias twice. Keep the row limit with the caller. Leave layout and its checks in T802.

## Done when

- [ ] Compare a bounded first reading with a direct reference on nested generated folders. Include an inaccessible or changed child, a link outside the requested root, two names for the same file, sparse and empty files and cancellation. Check coverage, memory, work left after leaving and whether a usable row can be returned to Files.
- [ ] Use the existing app and Kit conventions. Submit a focused change only if the traversal and identity requirements can be met with public facilities. Otherwise give Kit the smallest reproducible missing operation and keep the trial private. No real account data or visual changes.

## Log

- 2026-12-24T10:53Z started
- 2026-12-24T10:54Z Kit identifies names relative to an open folder. A held folder and its names can outlive its location under Home. Comparing the original and fresh locations after an ordinary move to Trash through the second view of a generated volume.
  - Testing the first rows by allocated size against a direct nested reference, with cross-folder hard links, inaccessible folders, mounts and cancellation.
- 2026-12-24T10:55Z blocked: The review stopped before the nested folder trial ran. No reader was delivered. The account-wide Large Files result remains unverified.
- 2026-12-24T10:55Z The assigned session declined this trial during planning. Existing T1398 measurements cover one directory only. No production traversal or replacement trial started.
- 2026-12-26T21:01Z unblocked: Resume the account storage comparison with a generated folder tree and public app reads only. Check which rows can be offered to Files with T1041. Keep the design separate.
- 2026-12-26T21:01Z started
- 2026-12-26T21:02Z The original nested scan remains on hold. The separate Settings comparison uses only generated rows in memory. It can check how the report handles partial readings, file sizes and ordering. It cannot verify folder access or a handoff to Files.
- 2026-12-26T21:03Z The Settings report orders valid rows by allocated bytes. It rejects the whole list for duplicate IDs and has no separate coverage field for personal files.
  - I am checking only generated rows in memory against that function. The nested reader and handoff to Files remain untested.
- 2026-12-26T21:04Z An in-memory comparison matched the full Settings sort of 65,536 generated rows at limits 1, 10, 64 and 257. All rows were examined for a complete result. The shortlist never exceeded the requested limit.
  - An interrupted prefix of 3,072 rows produced a different top seven. Canceling with the fourth synthetic batch pending emitted no final list or further progress. A separate simulated disk reading changed while the batch was pending.
- 2026-12-26T21:04Z Private replay and observations are in build/t1407. The in-memory comparison assumes stable input IDs and labels. It measured shortlist length and whole-process memory only.
  - Keep pending, partial, unavailable and canceled results separate from an empty list. No nested reader was delivered. Identity, access boundaries, cancellation of real work and the handoff to Files remain unverified. Both criteria stay open.
- 2026-12-26T21:05Z I repeated the comparison with 65,536 generated records. The first seven results after 3,072 records differed from the final seven. One repeated identifier suppressed the entire personal file list in the existing report. Neither case establishes an empty account.
- 2026-12-26T21:05Z blocked: The nested reader remains on hold. The in-memory ranking cannot establish coverage of actual folders, the identities of files or the handoff to Files. Both checks remain open.
