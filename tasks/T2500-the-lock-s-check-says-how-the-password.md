---
id: T2500
title: The lock's check says how the password was set, as the sign-in screen's does
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T19:01Z
parent: T2499
---

## Goal

After a wrong password the sign-in screen's answer says how the present password was set (`password_set`). The lock's own check answers a bare `{"answer":"wrong","seconds":N}`.

An administrator can also give a new password to somebody who is signed in. That person then sits at their own locked screen, types the old password, and is told only that it is wrong. The lock takes the new one from that moment (spec 26, section 18.5).

What the lock would need: the same field, in the same form and under the same conditions, in its answer on `/run/rouge/accounts-check`. It is there only after a password was checked and was wrong, only while that password counts, and not where it was set with the one before.

In the code: `os/accounts/src/own.rs` has `password_set()` and adds it for the sign-in alone (`screen_signin`). `os/accounts/src/check.rs` writes the lock's answer.

Specs that change with it:
- 26, section 18.5, "What tells the person": its last point names the sign-in screen alone.
- 26, section 18.4, and 34, section 2.1: the lock's answer has the field too.

The compositor reads the field on both connections with T2499, so the lock says it from the day that this lands. Until then the lock's half is shown with a stand-in only.

## Done when

- [x] The lock's check says `password_set` after a wrong password, under the same conditions as the sign-in screen's, with a test for each condition
- [x] It is not there after `early`, `busy` or `unavailable`, nor for a question to an administrator
- [x] Specs 26 and 34 say it, and an example line for the lock is beside `signin-wrong-new-password`

## Log

- 2026-12-29T01:27Z The lock's answer to a wrong password has `password_set` as the sign-in screen's: written with its tests on base/admin-question, being read.
- 2026-12-29T19:01Z checked: The lock's check says `password_set` after a wrong password, under the same conditions as the sign-in screen's, with a test for each condition
- 2026-12-29T19:01Z checked: It is not there after `early`, `busy` or `unavailable`, nor for a question to an administrator
- 2026-12-29T19:01Z checked: Specs 26 and 34 say it, and an example line for the lock is beside `signin-wrong-new-password`
- 2026-12-29T19:01Z On main. The lock says how the password was set, only beside a wrong one; the administrator's question never adds it, which follows from its code and has no row of its own.
- 2026-12-29T19:01Z done
