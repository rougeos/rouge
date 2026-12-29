---
id: T2617
title: Tests: a program that crashes in a test leaves its whole stack and its last lines
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T12:59Z
---

## Goal

When one of our programs crashes during a test of the system, the test's results should be enough to say why.

- In the test and development images the saved memory of a crash is not cut short.
- The results hold the last lines of each crashed program beside its stack. Where a stack cannot be read, one line says so and why.
- The product image's settings stay as they are.

## Log

- 2026-12-29T12:59Z started
- 2026-12-29T12:59Z The results now give a crashed program its last 200 lines and say why a stack is unreadable; host tests seen red. No size limit cut the core in the failed run; a planted crash in a virtual machine is being tried.
