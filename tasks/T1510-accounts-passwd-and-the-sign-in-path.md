---
id: T1510
title: Accounts: passwd and the sign-in path take the password as framed bytes
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T22:20Z
---

## Goal

The account service's password change and the path used at sign-in take the password in the same framed form as the password check and the sign-in screen's request.

One form for every request that carries a password keeps the handling in one place.

## Done when

- [ ] passwd and the sign-in path use the framed form, and the older form is gone or refused
