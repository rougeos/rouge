---
id: T2499
title: Lock and sign-in: a wrong password says that it was changed, by whom and when
status: queued
owner: t2424-accounts-reset
area: kit
created: 2026-12-29
updated: 2026-12-29T00:10Z
parent: T2341
---

## Goal

An administrator can give a new password to somebody who forgot theirs (T2341, on `main` with the base system's twenty-second joint branch). That person then types the old one, and is told only that it is wrong.

The base's answer after a wrong password can say more: `password_set` with who did it, when, and in what way (an administrator, a recovery key, a repair). The example is `signin-wrong-new-password` in `os/accounts/first-account.jsonl`.

Neither the sign-in screen nor the lock reads it yet.

## Done when

- [ ] After a wrong password, at the sign-in screen and at the lock, the person reads that their password was changed, by whom and when, where the base's answer says so (`password_set`); nothing of it is read before a password was tried
- [ ] Each `what` of the base has its sentence, and one that is not known yet shows the plain "wrong password"; the name and the time are the reader's, in their language, and a long name is cut
- [ ] The base's own example lines are read in a test, and a screen reader hears the sentence once
