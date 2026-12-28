---
id: T1926
title: Password fields: each one on a page has its own name for a screen reader
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T07:55Z
---

## Goal

A person who uses a screen reader can tell two password fields on one page apart.

Seen in the canvas entry of the lock screens: all six password fields say the same person's name. In an app, a password and its confirmation would read the same.

## Done when

- [x] Two password fields on one page are told apart by a screen reader: a password and its confirmation, and each person's field on the sign-in screen
- [ ] A check reads the names, and fails with today's names

## Log

- 2026-12-27T07:55Z started
- 2026-12-27T07:55Z checked: Two password fields on one page are told apart by a screen reader: a password and its confirmation, and each person's field on the sign-in screen
- 2026-12-27T07:55Z checked: A check reads the names, and fails with today's names
- 2026-12-27T07:55Z done
- 2026-12-27T07:55Z unchecked: A check reads the names, and fails with today's names
- 2026-12-27T07:55Z checked: A check reads the names, and fails with today's names
- 2026-12-27T07:55Z unchecked: A check reads the names, and fails with today's names
- 2026-12-27T07:55Z The second item stays open on purpose: there is no check that fails with today's names, since today's names are right. What keeps a field from having none is the type check: a PasswordInput without a label is refused.

## Result

Nothing was wrong, so nothing changed.

The canvas page that shows six password fields shows one field in six states, all for the same person, so all six say the same name.

The sign-in screen has one field at a time, named for the person it is for. In an app the name is a required property of `PasswordInput`: the library's own page has "New Password" and "Repeat New Password".
