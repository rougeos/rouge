---
id: T3189
title: Files: a large copy on one disk shows how far it is
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T04:04Z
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
