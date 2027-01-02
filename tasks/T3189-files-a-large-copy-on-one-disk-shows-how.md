---
id: T3189
title: Files: a large copy on one disk shows how far it is
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T04:16Z
parent: T3072
---

## Goal

A person copies a folder with very many files to another place on the same disk. The window says “0 bytes of 12 MB” with an empty bar until the end, and the total gets smaller. It looks as if nothing happens.

Seen on an installed image with 120,000 small files (gh-53242195641). Stop works and says “415 of 120,000 copied”, so the count is known.

Read in the code: on one disk the copy shares the data instead of writing it again, and shared data does not count as written.

Proposed: where a copy shares its data, the bar and the line go by items, “415 of 120,000 items”. The words and the look follow the transfer window as it is. If that changes how it looks in a way the owner would notice, they see it first.

## Done when

- [ ] While a folder of many files is copied on one disk, the bar moves and says how many items are done
- [ ] A copy to another disk shows bytes, speed and time left as today
- [ ] No byte rate is made up for data that is only shared (D518)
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
