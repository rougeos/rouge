---
id: T3038
title: Files: a test of moving to the Trash and back failed once, find out why
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:00Z
parent: T3033
---

## Goal

On a hosted runner, x86_64, the test “Kit moves and restores in a disposable Home” failed once, reading ‘entries’ of something that was not there (run 53128853853, homeTrash.test.mjs). It passed in the next run, and nobody had changed that code.

The Trash holds what a person may want back. So the cause is to be known: a fault of the test, of the runner, or of Files or the framework.

## Done when

- [ ] The cause is named, with the run or a repeat that shows it
- [ ] It is repaired, or the test is, and many repeats pass

## Log

- 2027-01-01T11:27Z started
- 2027-01-01T11:27Z t3038: read the failed run. The failing call is reopened.get for the byte-named folder right after moveToTrash; the subtest took 2.4 s, against about 45 ms in passing runs. The cache drops a listing that no window holds and no watch covers after 2 s, and this test turns watches off. Kit syncs the Trash record to disk before the move, so a busy disk can take that long. Now a red check that holds the move that long, and a repeat under load.
- 2027-01-01T12:00Z t3038: shown. Held for the recheck time, the move fails with the same message at once, and the test as on main failed 4 of 274 runs beside load (run 53132004393), three at the same line and one at the other unheld listing. The fault is the test's: it turns watches off and reads listings that nothing holds. A window holds the folder it shows, so Files does not lose one. Repair pushed on kit/t3038-trash-flake, repeats running.
