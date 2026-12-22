---
id: T505
title: Passwords — Save a login and retrieve it from the system keychain
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T13:36Z
parent: T118
---

## Goal

Coordinate keychain storage and autofill with OS (Q180, D148). Ask the owner about agent access in Q210 before implementing that part.

## Done when

- [ ] Use synthetic credentials to verify save, retrieval after restart and behavior while the store is locked. Keep credentials out of logs and UI state.
- [ ] Check the running app from a clean installation on main.
