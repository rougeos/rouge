---
id: T250
title: Kernel: limit ptrace between a person's own programs (Yama)
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-24T18:08Z
---

## Goal

Found by the services proposal (T213): our kernel has no Yama, so any program a person runs can trace (read and change the memory of) any other program of the same person that is not in a sandbox.

Decide whether the kernel gets Yama with ptrace limited to a program's own children by default, as most distributions ship, and what it breaks (debuggers in dev containers attach to their own children, which still works; attaching to a running program needs a setting).

## Done when

- [x] A measurement of what the default does on our image and a proposal; if taken, the kernel option and the setting are in the image and a test shows one program of a user cannot trace another

## Log

- 2026-12-24T18:08Z checked: A measurement of what the default does on our image and a proposal; if taken, the kernel option and the setting are in the image and a test shows one program of a user cannot trace another
- 2026-12-24T18:08Z done

## Result

On main, with T905. Only a parent may attach to a running program; test AT1 shows that one program of a person cannot attach to another, and that a debugger that starts its program still works.
