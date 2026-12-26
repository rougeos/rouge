---
id: T1510
title: Accounts: passwd and the sign-in path take the password as framed bytes
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-25T00:01Z
---

## Goal

The account service's password change and the path used at sign-in take the password in the same framed form as the password check and the sign-in screen's request.

One form for every request that carries a password keeps the handling in one place.

## Done when

- [ ] passwd and the sign-in path use the framed form, and the older form is gone or refused

## Log

- 2026-12-25T00:01Z The sign-in screen no longer asks through the root socket (it has a socket of its own, T1306), so the framed form left the root socket again.
  - What is left here is the terminal's side: passwd, and the text login's path through PAM. Only the test image has a text login, so this waits.
