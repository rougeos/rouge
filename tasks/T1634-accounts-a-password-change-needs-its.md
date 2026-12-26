---
id: T1634
title: Accounts: a password change needs its slow step fewer times
status: done
owner: t1482-agent
area: os
created: 2026-12-26
updated: 2026-12-26T20:07Z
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

## Log

- 2026-12-26T19:36Z Given to an agent, on top of the fifth joint branch (base/joint-5), where the account service's files are settled. T1557 first: it measures the worst case before anything is changed. Then T1634 on the same branch, base/account-waits.
- 2026-12-26T20:01Z started
- 2026-12-26T20:01Z Read the code and the library's interface: the three slow steps are a strict chain. The check of the old password gives the key that the new slot is written from, and the proof of the new password needs the slot written. libcryptsetup offers no way to reuse a derivation, and each one already uses 4 threads. So two is only possible without the proof of the new password, which this task keeps. No code changed; asking the coordinator.
- 2026-12-26T20:04Z blocked: Two slow steps cannot be had with the proof of the new password kept; the coordinator decides (keep three, or change what the task asks).
- 2026-12-26T20:07Z unblocked
- 2026-12-26T20:07Z done

## Result

Looked at, and nothing is built. The three slow steps of a password change hang on each other: the old password gives what the new one is stored with, and the proof that the new one works needs it stored. The library offers no way around it, and each step already uses four threads.

Doing it in two would mean giving up the proof that the new password opens the folder before the old one goes. That is not worth a second or two. The limit of 8 s and its test stay.
