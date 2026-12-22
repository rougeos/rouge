---
id: T250
title: Kernel: limit ptrace between a person's own programs (Yama)
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T08:15Z
---

## Goal

Found by the services proposal (T213): our kernel has no Yama, so any program a person runs can trace (read and change the memory of) any other program of the same person that is not in a sandbox.

Decide whether the kernel gets Yama with ptrace limited to a program's own children by default, as most distributions ship, and what it breaks (debuggers in dev containers attach to their own children, which still works; attaching to a running program needs a setting).

## Done when

- [ ] A measurement of what the default does on our image and a proposal; if taken, the kernel option and the setting are in the image and a test shows one program of a user cannot trace another
