---
id: T1135
title: Accounts: a new account and a password change take half the time
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T01:17Z
parent: T1117
---

## Goal

Making an account and changing a password take about half the time they take today, with no less protection for the folder.

Measured for T1117 on a hosted runner, five times each:

- Making an account takes 5.1 s. 2.7 s of it is cryptsetup measuring the machine, each time anew, to choose how much work one try of the password shall cost. The work itself is 1.0 s, and the same work again when the new folder is opened to be filled 1.1 s.
- Changing a password takes 5.7 s, 2.7 s of it for the same measuring.
- Two people at once wait for each other: up to 15.2 s for a password change, seen in 4 of main's last 11 runs, and 10.6 s for the second of two new accounts.

The way: the numbers are written down once, in place of being measured at every password, and protect a folder no less than today.

## Done when

- [ ] The numbers of a password's key derivation are fixed in the code, with the reason for them and what they cost on the lab PC, an M1 and a hosted runner
- [ ] On the lab PC a new account takes under 3 s and a password change under 4 s; on a hosted runner, whose processors are slower, under 5 s and 6 s; of two at once there, both under 15 s
- [ ] A folder made before opens as before, and gets the new numbers at its next password change
- [ ] The limits of T1117 for two at once come down from 20 s to 15 s
- [ ] Both outside readings are done and judged, and the accounts tests are green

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
