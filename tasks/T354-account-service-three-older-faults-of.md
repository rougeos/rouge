---
id: T354
title: Account service: three older faults of the space manager
status: done
owner: t178-room
area: os
created: 2026-12-21
updated: 2026-12-28T13:56Z
---

## Goal

Three faults in the account service's space manager that are older than the update-room work, found by its outside readings (2026-12-21). None loses data; each can refuse or delay something wrongly.

## Done when

- [x] A folder that is busy during a rebalance is left out of the plan of shares, not counted as an empty participant (today another folder can be shrunk by gigabytes for nothing and grown back at the next tick)
- [x] The service's request read has a time limit, and a failure to set the run folder's mode stops the start instead of being ignored
- [x] A sign-in's minimum is judged on the folder's real free space once mounted, not on the superblock's estimate, which reads higher (a folder can open with less than the minimum)

## Log

- 2026-12-21T17:47Z Coordinator: from the reading of T262's round 2 (2026-12-21), to look at here: space set aside past a folder's file system by a sign-in that is then refused, on a full partition (given back only at the next resize); a failed read of the partition inside a sign-in's need pass, which goes on without the transfer; a refusal's folders_used counting a left-out folder as 0 while open_count counts it
- 2026-12-27T19:54Z The busy folder's part is taken up in base/account-room (with T178's repairs), not merged yet: no folder gives back room on the word of a plan that counted a busy folder as empty; root test with each folder busy in turn.
- 2026-12-28T02:00Z assigned: t178-room
- 2026-12-28T02:00Z started
- 2026-12-28T02:00Z Taken up now, with what T178 left: the minimum judged on the folder's real room, a sign-in that fails after its folder was opened gives its room back, a failed reading is not taken for a good one, a second reading before another folder is asked. For the seventeenth joint branch, after both outside readings.
- 2026-12-28T02:03Z started
- 2026-12-28T02:03Z Taken up: first the check of the fifteenth's storage on the test PC (T178), then what is left of the three faults, with T178's last repairs, on base/storage-small.
- 2026-12-28T02:03Z assigned: t178-room
- 2026-12-28T03:03Z Two findings from main's own run of the fifteenth, both about the tests:
  - SPC9 was red: it writes 300 MiB for a person who has just signed in beside another, a moment before that person's share of the disk arrives. The test gets the wait that its neighbour has. Whether the share can come sooner is looked at with it.
  - S-C-died was not judged: in five tries the shrink had ended before the service was stopped. In almost every earlier run it did hit the moment, and passed. It has to hit it each time; a slower disk for the length of the try would do it.
- 2026-12-28T03:49Z base/storage-small at ff187daf4 is green in accounts-root (run 52217476012).
  - It holds the six small repairs, the rule for a busy folder, the SPC9 wait, the S-C-died test's moment, and a sign-in that no longer refuses when its last growth fails.
  - Next: the two outside readers, started by the coordinator. S-C-died and SPC9 are first run by the joint branch's image.
- 2026-12-28T04:52Z base/storage-small at ff79fac23 is green in accounts-root (run 52224919074) with the repairs that followed the outside readings.
  - Unit tests: 336 passed on the build machine; the hosted trial of them does not fit that runner.
  - S-C-died and SPC9 are still to be run by an image.
- 2026-12-28T06:32Z blocked: Built and in the seventeenth joint branch. Waits for that branch's run on an image, then it lands.
- 2026-12-28T13:56Z checked: A folder that is busy during a rebalance is left out of the plan of shares, not counted as an empty participant (today another folder can be shrunk by gigabytes for nothing and grown back at the next tick)
- 2026-12-28T13:56Z checked: The service's request read has a time limit, and a failure to set the run folder's mode stops the start instead of being ignored
- 2026-12-28T13:56Z checked: A sign-in's minimum is judged on the folder's real free space once mounted, not on the superblock's estimate, which reads higher (a folder can open with less than the minimum)
- 2026-12-28T13:56Z done

## Result

On main with the seventeenth joint branch. A busy folder is left out of the plan of shares, a silent request is dropped, and a sign-in is judged on the room its folder really has.
