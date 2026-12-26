---
id: T1634
title: Accounts: a password change needs its slow step fewer times
status: queued
owner: t1482-agent
area: os
created: 2026-12-26
updated: 2026-12-26T12:08Z
parent: T1117
---

## Goal

Changing a password feels quicker, and stays under its limit on a slow computer too.

A password change does the slow calculation that protects the password three times: for the old password, for the new one, and once more to check that the new one really opens the folder. On 2026-12-26 that took 8.01 s on a slow build machine that was also writing heavily, against a limit of 8 s. Six other runs took 4.9 to 6.8 s.

The limit stays (the owner, 2026-12-23: "We need to make sure we don't regress."). The way is to need the calculation fewer times, or two of them at the same time where memory allows, without giving up the check before the old password goes.

It touches the same files as the joint branch, so it starts after that has landed.

## Done when

- [ ] A password change does the calculation twice, or takes the time of two, and still checks the new password before the old one goes
- [ ] A cut at every step leaves a password that opens the folder, as today's test shows
- [ ] Its time beside heavy writing, before and after, from the same kind of build machine
