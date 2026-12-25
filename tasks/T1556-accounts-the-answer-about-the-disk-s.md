---
id: T1556
title: Accounts: the answer about the disk's space does not wait for a resize
status: in-progress
owner: t1521-joint
area: os
created: 2026-12-25
updated: 2026-12-25T17:20Z
parent: T1521
---

## Goal

The account service answers a question about the disk's space within its limit of two seconds, also while a folder is being resized on a full disk.

Seen on 2026-12-25 in a test that fills the disk on purpose: the answer took 2.7 seconds, because it waited for a folder whose resize was failing. On main it has taken up to 1.6 seconds in the same test, by chance of the moment.

Nobody sees it in the desktop: Settings reads a file that is kept up to date. The administrator's command and the tests ask this way.

## Done when

- [ ] The answer waits one second at most for all folders together, and says of a folder it did not get that it is busy
- [ ] A test holds a folder's lock for longer than that and gets the answer in time
- [ ] The account tests that need a folder's numbers ask again while it is busy

## Log

- 2026-12-25T17:08Z started
- 2026-12-25T17:20Z Repaired on base/joint-1, not pushed: an asked-for report waits 1 s for folders, then says busy. A new root test holds a folder's lock and passes; all 65 root tests and the unit tests pass.
- 2026-12-25T17:20Z Repaired in 41a2a0833 on the joint branch: the answer waits 1 s in all, then says which folder is busy.
  - A new test holds one folder's lock and gets the answer within 2 s, with the other folder's numbers whole.
  - All 65 tests that need root and 218 unit tests of the account service pass on the build machine. The full run in an image is on its way.
