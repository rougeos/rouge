---
id: T1776
title: Accounts: a person's own language and keyboard reach their session
status: in-progress
owner: t863-first-account
area: os
created: 2026-12-26
updated: 2026-12-26T22:27Z
parent: T863
---

## Goal

A person types with the keyboard they chose, and their apps speak the language they chose.

The first setup asks for both, and the account keeps them (T863). Nothing brings them into the person's session yet: found on 2026-12-26, when Kit saw that the desktop takes its keyboard once at its start and that nothing on the image sets it.

The rule is decided (D421): a person's own language and keyboard win, and the computer's hold where a person has none. Kit's half is that the desktop follows the computer's keyboard as it changes.

## Done when

- [ ] In a session the person's own language and keyboard are in force, and the computer's where the account has none
- [ ] The sign-in screen uses the computer's
- [ ] Kit has agreed how the desktop is told, and Apps what an app sees
- [ ] An image test signs in a person whose keyboard and language differ from the computer's

## Log

- 2026-12-26T20:19Z Settled with Kit: the account service publishes each person's own keyboard in a small file, /run/rouge/keyboard/<uid>.json, there before the sign-in and replaced when it changes. The desktop watches it (T1774) and follows the computer's keyboard where the file is missing.
  - The language goes into the session's environment; a change holds from the next sign-in.
  - Built after T1557, which works on the same service.
- 2026-12-26T22:27Z started
