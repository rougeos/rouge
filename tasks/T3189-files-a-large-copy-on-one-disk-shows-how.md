---
id: T3189
title: Files: a large copy on one disk shows how far it is
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T07:13Z
blocked: Waiting for image 48, which carries desktop 98: a look on an installed image with a large folder on one disk, and a copy to another disk
parent: T3072
---

## Goal

A person copies a folder with very many files to another place on the same disk. The window says “0 bytes of 12 MB” with an empty bar until the end, and the total gets smaller. It looks as if nothing happens.

Seen on an installed image with 120,000 small files (gh-53242195641). Stop works and says “415 of 120,000 copied”, so the count is known.

Read in the code: on one disk the copy shares the data instead of writing it again, and shared data does not count as written.

Proposed: where a copy shares its data, the bar and the line go by items, “415 of 120,000 items”. The words and the look follow the transfer window as it is. If that changes how it looks in a way the owner would notice, they see it first.

## Done when

- [x] While a folder of many files is copied on one disk, the bar moves and says how many items are done
- [ ] A copy to another disk shows bytes, speed and time left as today
- [x] No byte rate is made up for data that is only shared (D518)
- [ ] Seen on an installed image, in the copy of a large folder

## Log

- 2027-01-02T04:04Z started
- 2027-01-02T04:06Z Plan.
  - Cause, read in the code: a copy on one disk shares data, and shared sizes are taken out of the total (folderCopy.ts), so the total shrinks to nothing and nothing counts as written.
  - Decided in folderCopy.ts; carried by transferQueue, transferRequests, useTransfers and transferProgress; shown by transferRow, transferText and transferSidebar.
  - Rule: from the first file that is shared, the folder goes by items to its end, with no rate. The bar carries on from where the bytes had it and covers what is left by items, so it never goes back or jumps. Before any file is shared, as today.
  - No time left: the code has none for anything today.
- 2027-01-02T04:10Z Built and pushed to kit/t3189-copy-progress. Line and bar by items where data is shared, no rate; the sidebar's summary follows. Types, Files' tests, plan_test and imports_test pass on the Mac (the folder tests run on Linux only).
  - A reflink trial in a hosted kit job refused both folders (gh-53246035865): the check uses a stand-in there that only says each copy was shared. A real copy runs next on a btrfs volume on a hosted runner.
- 2027-01-02T04:16Z Handed on: kit/t3189-copy-progress at 2720211059; hosted runs gh-53246452322, gh-53246463647 and gh-53246483879 (real copy on btrfs) are started and not yet read.
- 2027-01-02T04:20Z Coordinator's reading of 2720211059: right as built, nothing to repair in the source.
  - The share is set and the file counted in one step, so the bar has no division by nothing and never goes back. Files that are lost leave it short, not wrong.
  - Stills looked at, light and dark: the transfer window and the sidebar keep their look, only the line says items.
  - The rule is written in specs/16. Still to read: the three hosted runs.
- 2027-01-02T04:24Z Read x86_64 gh-53246463647 and the real btrfs copy gh-53246483879. Both are red, each time through a fault of the new checks and not of Files.
  - On btrfs the disk shares, and the folder tests pass there, 43 with 0 failures, the five new ones too.
  - The new window check stopped before its start: it tried the disk in the account's folder, which it had locked itself. It asks inside Files now.
  - On a disk that cannot share, the stand-in let the real copy's first count of bytes through, which Kit's copy never gives when data is shared. It does not now.
  - In the x86_64 run every other check of files-home up to there passed. Repaired in da228d7dc4, and all three runs are started again.
- 2027-01-02T04:32Z A real copy on a disk that shares data, in a real window on arm64 (btrfs, gh-53247809593): 60 PASS, 0 FAIL, 0 UNJUDGED.
  - The line and the bar went together from 368 of 3,000 items at 12% to 2,904 at 97%, never back, with no rate and no bytes. All 3,000 files arrived. The folder tests there: 43 pass, 0 fail.
  - Joined on kit/apps-98 with T3182. Both processors run with the stand-in next.
- 2027-01-02T04:39Z checked: While a folder of many files is copied on one disk, the bar moves and says how many items are done
- 2027-01-02T04:39Z checked: No byte rate is made up for data that is only shared (D518)
- 2027-01-02T04:39Z Both processors are green at da228d7dc4, with the stand-in for a disk that shares: x86_64 gh-53247822257 and arm64 gh-53247822315, each 386 PASS, 0 FAIL, 0 UNJUDGED in files-home, and 58 tests with 0 failures.
  - Without the change five tests fail, and a folder whose data is all written goes by bytes with the change and without it.
  - The window check itself was not seen failing on the old source: that part gave no result.
  - Still open: a copy to another disk, and a large folder, on an installed image with desktop 98.
- 2027-01-02T04:47Z On kit/apps-98 at 1cd50f7205 for desktop 98, green there on both processors (gh-53248637812, gh-53248637790).
- 2027-01-02T05:02Z blocked: Waiting for desktop 98 to land (it is in kit/apps-98), then a large folder on one disk and a copy to another disk on an installed image.
- 2027-01-02T07:13Z On main with desktop 98 (3674a48aae).
- 2027-01-02T07:13Z blocked: Waiting for image 48, which carries desktop 98: a look on an installed image with a large folder on one disk, and a copy to another disk
