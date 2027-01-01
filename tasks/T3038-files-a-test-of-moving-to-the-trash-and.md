---
id: T3038
title: Files: a test of moving to the Trash and back failed once, find out why
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T15:07Z
parent: T3033
---

## Goal

On a hosted runner, x86_64, the test “Kit moves and restores in a disposable Home” failed once, reading ‘entries’ of something that was not there (run 53128853853, homeTrash.test.mjs). It passed in the next run, and nobody had changed that code.

The Trash holds what a person may want back. So the cause is to be known: a fault of the test, of the runner, or of Files or the framework.

## Done when

- [x] The cause is named, with the run or a repeat that shows it
- [x] It is repaired, or the test is, and many repeats pass

## Log

- 2027-01-01T11:27Z started
- 2027-01-01T11:27Z t3038: read the failed run. The failing call is reopened.get for the byte-named folder right after moveToTrash; the subtest took 2.4 s, against about 45 ms in passing runs. The cache drops a listing that no window holds and no watch covers after 2 s, and this test turns watches off. Kit syncs the Trash record to disk before the move, so a busy disk can take that long. Now a red check that holds the move that long, and a repeat under load.
- 2027-01-01T12:00Z t3038: shown. Held for the recheck time, the move fails with the same message at once, and the test as on main failed 4 of 274 runs beside load (run 53132004393), three at the same line and one at the other unheld listing. The fault is the test's: it turns watches off and reads listings that nothing holds. A window holds the folder it shows, so Files does not lose one. Repair pushed on kit/t3038-trash-flake, repeats running.
- 2027-01-01T12:30Z t3038: pausing for the red check of T3033 in desktop 91; repeats of the repaired Trash test are running (run 53135460929).
- 2027-01-01T12:33Z t3038: repaired at a8b90d8459 on kit/t3038-trash-flake. On hosted x86_64 beside load (run 53135460929): the test with the move held for the recheck time passes, and 217 repeats passed with none failed (the test as on main: 4 of 274 failed). Only the test changed; not yet on main.
- 2027-01-01T12:33Z checked: The cause is named, with the run or a repeat that shows it
- 2027-01-01T12:33Z checked: It is repaired, or the test is, and many repeats pass
- 2027-01-01T12:33Z Read and accepted by the coordinator: kit/t3038-trash-flake, a8b90d8459, for desktop 92. The test failed 4 times in 274 under load, and after the repair never in 217. The fault was the test's: it read a folder that no window held, and a slow disk let it go. arm64 is seen with 92's own run.
  - Read in the code only, not seen: where a folder can’t be watched, a move may be refused as changed when the folder is read again in the middle of it. Nothing is lost, and the person can try again.
- 2027-01-01T15:07Z done

## Result

The test of moving to the Trash and back no longer fails now and then. On main with desktop 92 (466f14c760).
