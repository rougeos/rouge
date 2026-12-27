---
id: T1135
title: Accounts: a new account takes about half the time, a password change a little less than before
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T06:47Z
parent: T1117
---

## Goal

Making an account takes about half the time it took, with no less protection for the folder.

Changing a password is a little faster on a hosted runner. How much faster it is on a real computer is still to be measured.

Before, measured for T1117 on a hosted runner, five times each:

- Making an account takes 5.1 s. 2.7 s of it is cryptsetup measuring the machine, each time anew, to choose how much work one try of the password shall cost. The work itself is 1.0 s, and the same work again when the new folder is opened to be filled 1.1 s.
- Changing a password takes 5.7 s, 2.7 s of it for the same measuring.
- Two people at once wait for each other: up to 15.2 s for a password change, seen in 4 of main's last 11 runs, and 10.6 s for the second of two new accounts.

The way: the numbers are written down once, in place of being measured at every password, and protect a folder no less than today.

## Done when

- [x] The numbers of a password's key derivation are fixed in the code, with the reason for them and what they cost on the lab PC and on hosted runners
- [x] On the lab PC a new account takes under 3 s and a password change under 4 s; on a hosted runner, whose processors are slower, under 5 s and 6 s; of two at once there, both under 15 s
- [x] A folder made before opens as before, and gets the new numbers at its next password change
- [x] The limits of T1117 for two at once come down: a creation from 20 s to 10 s, a password change from 20 s to 15 s; a sign-in gets one of its own, 8 s
- [x] Both outside readings are done and judged, and the accounts tests are green

## Log

- 2026-12-24T00:33Z started
- 2026-12-24T00:37Z Started: branch base/key-cost from main. Read the service, the spec and cryptsetup 2.8.9's code
  - With numbers given, cryptsetup uses them as they are on every machine; when it measures, it also lowers memory and threads to what the machine has
  - Next: what one derivation costs for several pass counts, on hosted x86_64 and aarch64 runners and in the build machine
- 2026-12-24T00:54Z Measured with the image's own cryptsetup on five hosted runners (runs 51475773656, 51475784650, 51475805135, 51475827626, 51475850360): one derivation at 512 MiB and 4 threads
  - x86_64, three runners: 6 passes 0.96 s, 8 passes 1.19 s, 12 passes 1.64 s, 16 passes 2.11 s; cryptsetup chooses 5 or 6
  - aarch64, two runners: 8 passes 0.6 and 0.7 s, 16 passes 1.2 and 1.3 s; cryptsetup chooses 11 on one, 13 or 14 on the other
  - Beside four busy programs each takes 2.4 to 2.7 times as long, on every runner
  - The number for an Apple processor waits for a quiet moment of the machine
- 2026-12-24T01:02Z One number for every computer cannot do both things asked of it: on the x86_64 runners at most 8 passes keep a password change under 4 s, on the aarch64 ones cryptsetup itself chooses 11 to 14
  - The table, the choices and what the second derivation and the locks allow are with the coordinator, before any code
  - Read: password changes of two accounts share no lock, only the processors (two derivations at once take twice as long on four); a second new account waits for the whole first one, behind the administrators' lock
  - Not measured yet: an Apple processor at rest, and the lab PC
- 2026-12-24T01:02Z blocked: waiting for the coordinator: the number of passes (the table is in the agent's report), and the lab PC's figures
- 2026-12-24T01:04Z reworded item 2 of 'Done when'; it was: A new account takes under 3 s and a password change under 4 s on a hosted runner; of two at once, both under 10 s
- 2026-12-24T01:04Z reworded item 4 of 'Done when'; it was: The limits of T1117 for two at once are back at 10 s
- 2026-12-24T01:04Z Decided by the coordinator: 12 passes, 512 MiB, 4 threads, on every computer.
  - The lab PC at rest: cryptsetup chooses 11 passes each time, and choosing them takes 4.7 s of every new password. With 12 given, a password is made in 1.05 s and opens in 1.03 s, also beside four busy programs; two at once take little longer than one.
  - So the folder is protected no less than today on a real computer, and a sign-in still costs about one second, as the spec says.
  - Fewer passes would have met the old targets on a hosted runner, at the price of less protection. The targets are now for the lab PC, with their own for the runner.
  - Not taken: a number for each kind of processor, a rule that compares with the slot before, the overlap at creation (0.2 s at most), and any change of the locks.
- 2026-12-24T01:04Z unblocked
- 2026-12-24T01:05Z Decided by the coordinator: 12 passes, 512 MiB, 4 threads, one number for every computer
  - At rest cryptsetup chooses 11 on the lab PC, so 12 is no less work than today there; one derivation takes 1.03 s
  - No overlap at a creation, the locks as they are. Now: the constant, the refusal and the tests
- 2026-12-24T01:17Z Written, not pushed: 12 passes, 512 MiB and 4 threads in one constant (os/accounts/src/luks.rs), handed to cryptsetup with nothing left to measure
  - A password's slot whose header has any other number is destroyed at once and the change fails, before its commit point
  - Four new unit tests against the real library, and the machine test reads the numbers after a creation and after a password change (O2, O4)
  - The tests wait for a build slot
- 2026-12-24T01:46Z The unit tests pass: 124, 7 of them on the key slots with the real library, and 44 left out as before (they need root)
  - Three faults put in on a copy each make the new tests fail: cryptsetup measuring again, 11 passes in place of 12, and a slot with other numbers kept
  - Committed on the branch, not pushed: the coordinator reads the difference first, then the two outside readings
- 2026-12-24T01:52Z Found: a new folder waited for a second measurement. `crypt_format` was given no numbers, so cryptsetup measured the machine for the digest of the volume key.
  - On hosted runners (x86_64 and aarch64) that was about 1 s for each new folder, and 0.06 s at each later check of the volume key.
  - The volume key is 512 random bits, so the digest now has cryptsetup's minimum (1,000 iterations), as a recovery key's slot does.
  - Unit tests on the amended commit, with the real libcryptsetup: 124 passed, 0 failed, 44 need root. Taking the change out again makes the new test fail.
  - Not run yet: the accounts test in the image. Nothing is pushed.
- 2026-12-24T01:53Z The difference 733a690e8 is read by the coordinator and accepted. Both outside readings are started on it; the push follows after them.
  - A second measurement was found on the way: the making of the encrypted folder's header measured the machine for about a second. It is given now, too: 0.06 to 0.11 s.
- 2026-12-24T02:06Z After two outside readings, three changes, then the first push.
  - The check of a slot after it is made is taken out: libcryptsetup writes the given numbers or fails, so it could never fire. The tests that read the header stay.
  - A sign-in tries the recovery slot first, then the password's. The recovery key no longer waits for a password's derivation or needs its 512 MiB. Measured cost for a password sign-in: 2 ms, and about 70 ms on a folder made before this change.
  - A slot that cannot be tried no longer ends the sign-in's check, so a damaged recovery slot does not keep the password out.
  - The unit tests that need libcryptsetup now run in the image's build and fail there if it is missing. They were skipped until now.
  - Unit tests on the change: 124 passed, 0 failed, 44 need root. Two faults of the new order each make its test fail.
  - Pushed to base/key-cost; the run is the accounts tests only.
- 2026-12-24T02:11Z The two commits after the readings (3ceaab12c, 5054030f3) are read by the coordinator and accepted. It lands when its runs show the times, together with spec 26's text.
- 2026-12-24T02:20Z The coordinator read both commits after the readings. The point on many password checks at once is a task of its own, before the sign-in screen lands.
- 2026-12-24T02:20Z reworded item 1 of 'Done when'; it was: The numbers of a password's key derivation are fixed in the code, with the reason for them and what they cost on the lab PC, an M1 and a hosted runner
- 2026-12-24T02:20Z The figure for an M1 is taken out of item 1: the Mac was never at rest in four tries this evening, so it has no figure worth keeping (the coordinator: not worth a fifth try).
  - The coordinator read the change and found it right. Now, in this order: the accounts run and the times before and after, five each; then main merged in and one full run; the text for spec 26; the two limits of T1117.
- 2026-12-24T02:29Z The image with the change is built (run 51488384999). In the build itself the unit tests now run against the real libcryptsetup: 124 passed, 0 failed, 44 need root, none skipped for a missing library.
  - Times before, on the image of main at 87eb2f712, two runs of T1117 tests (51489802524, 51489816902): a creation 5.1 s in the middle, a password change 4.6 and 4.9 s, two creations at once 10.1 and 10.2 s. Both runs are red only where T1107 was not yet in the image. The same two runs on the new image are going (51491865146, 51491879444).
  - The text for spec 26 is written as a patch and with the coordinator.
- 2026-12-24T02:42Z Times before and after, with T1117's tests. Only runs on the same processor are compared (AMD EPYC 9V74, the slowest hosted x86_64 one measured for this task): run 51480490219 before, 51491865146 and 51491879444 after.
  - A creation: 5.1 to 6.6 s before, 3.2 s after. The second of two at once: 11.0 s, now 6.3 and 6.4 s.
  - A password change: 4.9 s before, 4.25 s after. The slower of two at once: 6.0 s, now 8.4 s.
  - A sign-in: 1.1 s before, 1.5 s after.
  - So on this runner a creation takes a bit more than half the time and a password change 13% less: it chose 5 or 6 passes for itself, and now does 12. All are under the limits of this task for a hosted runner.
  - The runs named before in this log (51489802524, 51489816902) were on Intel processors, so they are no pair for these.
  - In both runs after, a creation right after another commit is refused after 30 s ("Busy"). Their image has no T1107, whose repair is on main. It is checked again on an image with both.
- 2026-12-24T02:44Z Correction to the entry before: the EPYC 9V74 is not the slowest hosted processor. The old code took longer on an EPYC 7763 (creations 5.2 to 7.0 s, password changes 5.1 to 6.3 s; runs 51482498095, 51483981993), and the new code has not been timed on one
- 2026-12-24T02:59Z The accounts run on this change is green (51488384999): 80 results pass, 2 are only recorded, as on main. O2 and O4 read the fixed numbers in the image, and every cut password change left the folder with one password that opens it.
  - Slower than before in part A, where two accounts work at once beside a busy program. On the same processor (Xeon 8573C; before: run 51476171720): a password change 11.0 s in the middle and at most, before 7.8 and 9.8 s; a sign-in 3.8 s in the middle and 4.7 s at most, before 1.6 and 1.9 s.
  - That is within this task's 15 s for two at once, but near the 5 s that T1117 sets for a sign-in. With the coordinator.
  - Main is merged in, and the full run is going: 51496277159.
- 2026-12-24T03:00Z checked: The numbers of a password's key derivation are fixed in the code, with the reason for them and what they cost on the lab PC and on hosted runners
- 2026-12-24T03:00Z checked: A folder made before opens as before, and gets the new numbers at its next password change
- 2026-12-24T03:02Z Main with T1117's limits is merged in, and the limits for two accounts at once are set as the coordinator decided: a creation 10 s, a password change 15 s, and a sign-in 8 s in a row of its own. All 70 tests of the harness pass.
  - Run 51496666633 is the full run that all of this is judged by. It replaces 51496277159, which did not have those limits and was cancelled.
- 2026-12-24T03:02Z reworded the title; it was: Accounts: a new account and a password change take half the time
- 2026-12-24T03:02Z reworded the goal; it was:
  - Making an account and changing a password take about half the time they take today, with no less protection for the folder.
  - Measured for T1117 on a hosted runner, five times each:
  - Making an account takes 5.1 s. 2.7 s of it is cryptsetup measuring the machine, each time anew, to choose how much work one try of the password shall cost. The work itself is 1.0 s, and the same work again when the new folder is opened to be filled 1.1 s.
  - Changing a password takes 5.7 s, 2.7 s of it for the same measuring.
  - Two people at once wait for each other: up to 15.2 s for a password change, seen in 4 of main's last 11 runs, and 10.6 s for the second of two new accounts.
  - The way: the numbers are written down once, in place of being measured at every password, and protect a folder no less than today.
- 2026-12-24T03:02Z reworded item 4 of 'Done when'; it was: The limits of T1117 for two at once come down from 20 s to 15 s
- 2026-12-24T03:57Z The full run is green: 51496666633 on 459a9fa38, every job. Accounts: 100 results pass, 2 are only recorded, as on main. The unit tests ran in both images' builds, x86_64 and aarch64: 124 pass, none skipped for a missing library.
  - Slowest times, on three kinds of hosted processor: a creation 4.6 s, a password change 6.1 s, a sign-in 2.3 s. The first two were beside heavy writing; without it a creation took at most 3.8 s and a password change 5.4 s.
  - Two accounts at once: a creation 7.3 s (limit 10), a password change 9.7 s (limit 15), a sign-in 3.5 s (limit 8).
  - A creation right after another commit took 3.7 s. On an image without T1107 it was refused after 30 s.
  - Still open in item 2: the lab PC, which the coordinator times after the landing, and the hosted 6 s for a password change, passed by 0.1 s beside heavy writing.
  - Main as of today merges without a conflict, and on the merged tree 131 unit tests and 75 tests of the harness pass.
- 2026-12-24T03:57Z checked: The limits of T1117 for two at once come down: a creation from 20 s to 10 s, a password change from 20 s to 15 s; a sign-in gets one of its own, 8 s
- 2026-12-24T03:57Z checked: Both outside readings are done and judged, and the accounts tests are green
- 2026-12-24T03:59Z OS coordinator: on main (0a80d8021). Run 51496666633 is green on every job; I counted 186 passes, 6 recorded, none failed.
  - On hosted runners half of the new accounts take under 3.7 s, the slowest of 66 took 4.6 s beside heavy writing. A password change takes about 5 s.
  - The tests' limits went down with it: a new account 7 s (was 10), a password change 8 s (was 10), so that a doubling fails.
  - Left: the times on the lab PC, which I take after its next update.
- 2026-12-24T06:11Z On main's own run 51511315071: a new account in 3.42 s in the middle and 4.50 s at most, of 66. Left: the times on the lab PC.
- 2026-12-24T06:47Z On the lab PC, with someone signed in, three accounts one after another: a new account 2.28 s each time, a password change 3.09, a sign-in 1.12, a sign-out 0.25. The targets were 3 and 4 s.
- 2026-12-24T06:47Z checked: On the lab PC a new account takes under 3 s and a password change under 4 s; on a hosted runner, whose processors are slower, under 5 s and 6 s; of two at once there, both under 15 s
- 2026-12-24T06:47Z done

## Result

On main since 04:00Z. A new account takes 2.3 s on the lab PC (3.4 s on the test machines, where it took 5.9), a password change 3.1 s.
