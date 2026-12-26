---
id: T1679
title: Checks: a part that judges times says how fast its machine was
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:01Z
---

## Goal

A test part that measures times also measures the machine it ran on, so that a slow product is never mistaken for a slow machine, or the other way round.

On 2026-12-26 one part went red with accounts taking 20 s to make (limit 7 s). Its machine was about four times slower at everything, the start of the kernel included, and the same part was green on three other machines that day. That had to be worked out by hand from other runs.

The limits stay as they are, and a part over its limit stays red. What is new is one line that says how fast the machine was: a fixed piece of computing before and after the tests, and the share of time that the machine's owner took away from it.

## Done when

- [ ] Each part that judges times prints and stores the machine's speed before and after, and the time taken away from it
- [ ] The verdict names the machine's speed beside a time over its limit
