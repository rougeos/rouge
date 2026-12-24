---
id: T1135
title: Accounts: a new account and a password change take half the time
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T00:37Z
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
- [ ] A new account takes under 3 s and a password change under 4 s on a hosted runner; of two at once, both under 10 s
- [ ] A folder made before opens as before, and gets the new numbers at its next password change
- [ ] The limits of T1117 for two at once are back at 10 s
- [ ] Both outside readings are done and judged, and the accounts tests are green

## Log

- 2026-12-24T00:33Z started
- 2026-12-24T00:37Z Started: branch base/key-cost from main. Read the service, the spec and cryptsetup 2.8.9's code
  - With numbers given, cryptsetup uses them as they are on every machine; when it measures, it also lowers memory and threads to what the machine has
  - Next: what one derivation costs for several pass counts, on hosted x86_64 and aarch64 runners and in the build machine
