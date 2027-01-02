---
id: T3106
title: Live queries: a small database that two processes share and a full disk cannot end
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:22Z
parent: T3098
---

## Goal

The settings of an app are to stand in Settings (T3098). The app and the process of its page then write to one small database, often at the same time.

Today that is not safe. Two processes that share a database in our usual mode map a shared memory file, and on a full disk the first write to it ends the whole app (T1694).

Proposed: for this small store the older journal of SQLite, which has no such file. Writes are rare and tiny, so that it is slower does not matter. What follows changes from outside watches the log of the usual mode today and has to follow the database's own file here.

## Done when

- [x] Two processes share a small database without a shared memory file, and each follows the other's change at once
- [x] On a full disk the write is refused with an error, the old value stays and neither process ends, in a check on both processors
- [x] app-structure.md says when to use it, and when not

## Log

- 2027-01-01T20:02Z started
- 2027-01-01T20:02Z The lead has approved the plan of spec 18 for the owner (T3098). Given to an agent, for desktop 95; the pilot in Terminal waits for it
- 2027-01-01T20:09Z Built on kit/t3106-shared-db (a0efe32155): LiveDb.open(path, { isSmallShared: true, steps }) keeps SQLite's rollback journal, watchExternal follows the database's file. Tests with two real processes pass on macOS; full ext4 and btrfs are being measured on hosted runners
- 2027-01-01T20:42Z checked: Two processes share a small database without a shared memory file, and each follows the other's change at once
- 2027-01-01T20:42Z checked: On a full disk the write is refused with an error, the old value stays and neither process ends, in a check on both processors
- 2027-01-01T20:42Z checked: app-structure.md says when to use it, and when not
- 2027-01-01T20:42Z Measured on hosted runners, both processors (53196377091, 53196379429 for the quota; 53194814291, 53194811761 for a full disk):
  - on full ext4 and btrfs the write is refused with 'database or disk is full', the old value stays, both processes live, and a write works once there is room.
  - A change reaches the other process in about 5 ms. Ordinary WAL sharing maps settings.sqlite-shm; this maps nothing.
  - Under a btrfs quota SQLite says 'unable to open database file' instead of 'full'.
  - Last: a whole kit run of the branch
- 2027-01-01T22:06Z Whole kit run 53196812771 (head 7074b6a007, both processors): green but one check in behaviour-3 on x86_64, lock-move.gold.signs-in-again, seen before on other work (T1747, T2600).
  - The branch's head efc62b65a4 adds one line of docs after it. Ready for the coordinator to read and land
- 2027-01-01T23:22Z done

## Result

On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947)
