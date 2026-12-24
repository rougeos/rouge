---
id: T1178
title: Accounts: a limit for password checks at the same time, before the sign-in screen
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T18:08Z
parent: T1135
---

## Goal

Checking a password takes 512 MB of memory for about a second. The account service does one at a time for each account, and has no limit over all accounts.

Today only programs of the system can ask for one, so nothing can go wrong in daily use. The sign-in screen will be a second way to ask. Before it lands, the service gets a limit that fits the computer's memory.

Found while reading T1135's change.

## Done when

- [x] No more password checks run at once than the computer's memory allows; the others wait their turn, in order
- [x] A person who signs in while others wait is not held up for longer than the limit in T1117
- [x] A test asks for many at once on a small machine, and the service stays up

## Log

- 2026-12-24T06:23Z Moved up: the desktop's sign-in screen (T1276) waits for it. Given to an agent: a short page, then the change and its tests, all local. It is pushed after the private Trash (T783) and the line for slow requests (T1117), which change the same service, and after both outside readings.
- 2026-12-24T06:26Z started
- 2026-12-24T06:26Z Read the service: passwords are derived in the service's own thread (sign-in 1, creation 2, change 3, repair 2), always under the account's lock. Writing the short page.
- 2026-12-24T06:42Z Rule: one password check at a time, on every computer; a turn per check, first come; page in build/t1178/page.md.
- 2026-12-24T06:42Z Unit tests pass on the build machine (142, root tests left out). Part HC has HC7. Run by hand against the service on the build machine: fails without the change, passes with it (554 MiB at most, sign-in 5.2 s behind three checks, sign-out 0.2 s). The image's own run has not been made: not pushed.
- 2026-12-24T06:42Z Committed on base/password-turns, signed, not pushed; diff and proposed spec 26 text in build/t1178/. Waits for the two outside readings and for T783 and T1117 to land.
- 2026-12-24T06:44Z The change is written and read by the coordinator: one password check at a time on every computer, a turn for each derivation, first come first; a sign-out moves its account's check to the front.
  - In the harness on the build machine, with a cap of 3 GB: before, the service was ended for memory; after, it holds 554 MB at most, and the right sign-in beside the wrong ones takes 5.2 s.
  - Both outside readings are started on f09e8c88f. The push follows after T783 and T1117's second stage.
- 2026-12-24T06:55Z Both outside readings are done and checked against the code; the design stays. One last round with the agent:
  - only pbkdf2 counts as a cheap slot, and a cheap slot never waits;
  - the words on giving up and on the bound of a sign-out are made true;
  - HC7 counts every reply, has time limits, and gets a sign-out while wrong passwords are being checked.
- 2026-12-24T07:02Z Review round in one signed commit, not pushed. Unit tests 145 pass. HC7 by hand: passes; without the move to the front the sign-out takes 8.4 s (1.9 s with it). Waits for T783 and T1117 on main.
- 2026-12-24T07:15Z The changes after the outside readings (75a921b8e) are read and accepted.
  - Next: T783 and T1117 land first, then a merge, one push and one full run. The 8 s limit for a sign-in beside many wrong passwords is judged there for the first time on a hosted runner.
- 2026-12-24T07:21Z The lock and sign-in screens' page (T1276) is agreed from the base's side. What follows this task: T1305 (a request that only checks a password), then T1306 and T1307.
- 2026-12-24T08:23Z It builds on T1117's branch as soon as that is pushed, so that both full runs go side by side.
- 2026-12-24T08:36Z T1117 is pushed: base/slow-requests at bdf82abcc, main's 313230431 merged in. Its full run is under way, so it may still get a fix on top.
  - Its own trigger lines in base.yml and accounts-root.yml go at the merge.
- 2026-12-24T09:35Z T1117 is on main; merging main into base/password-turns.
- 2026-12-24T09:43Z Merged main (4f060e410); the wait is logged as 'waiting for a turn'. 157 unit tests, 284 harness tests, HC7 by hand (2 requests an account now). Pushed base/password-turns at 44afaa912 for one full run.
- 2026-12-24T09:44Z The build machine has 39 unit tests that fail there on any tree, main's too (seen at 09:42Z on main's own code). The image's build runs them all, green.
- 2026-12-24T10:29Z Root run 51558195564: one red, a space test that depends on btrfs missing a commit. It now repeats until one is missed; 20 of 20 alone on the build machine (1 to 3 rounds). Local commit, held for the full run.
- 2026-12-24T18:08Z checked: No more password checks run at once than the computer's memory allows; the others wait their turn, in order
- 2026-12-24T18:08Z checked: A person who signs in while others wait is not held up for longer than the limit in T1117
- 2026-12-24T18:08Z checked: A test asks for many at once on a small machine, and the service stays up
- 2026-12-24T18:08Z done

## Result

On main. Password checks take turns, one place for each account. In the full run (51558195711) the right password signed in after 5.5 s beside 26 wrong ones for other accounts (limit 8), and the service took 521 MiB at the most.
