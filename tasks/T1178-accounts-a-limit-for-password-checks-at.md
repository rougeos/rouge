---
id: T1178
title: Accounts: a limit for password checks at the same time, before the sign-in screen
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:20Z
parent: T1135
---

## Goal

Checking a password takes 512 MB of memory for about a second. The account service does one at a time for each account, and has no limit over all accounts.

Today only programs of the system can ask for one, so nothing can go wrong in daily use. The sign-in screen will be a second way to ask. Before it lands, the service gets a limit that fits the computer's memory.

Found while reading T1135's change.

## Done when

- [ ] No more password checks run at once than the computer's memory allows; the others wait their turn, in order
- [ ] A person who signs in while others wait is not held up for longer than the limit in T1117
- [ ] A test asks for many at once on a small machine, and the service stays up
