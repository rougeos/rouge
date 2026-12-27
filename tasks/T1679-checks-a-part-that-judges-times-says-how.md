---
id: T1679
title: Checks: a part that judges times says how fast its machine was
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T23:12Z
---

## Goal

A test part that measures times also measures the machine it ran on, so that a slow product is never mistaken for a slow machine, or the other way round.

On 2026-12-26 one part went red with accounts taking 20 s to make (limit 7 s). Its machine was about four times slower at everything, the start of the kernel included, and the same part was green on three other machines that day. That had to be worked out by hand from other runs.

The limits stay as they are, and a part over its limit stays red. What is new is one line that says how fast the machine was: a fixed piece of computing before and after the tests, and the share of time that the machine's owner took away from it.

## Done when

- [x] Each part that judges times prints and stores the machine's speed before and after, and the time taken away from it
- [x] The verdict names the machine's speed beside a time over its limit

## Log

- 2026-12-26T18:17Z started
- 2026-12-26T18:18Z Committed on base/licenses (not pushed). Parts that judge times now print and store the machine speed (fixed loop before and after) and steal time.
  - No usual value yet: read it from the times files of hosted runs, then set USUAL in os/tests/request_times.py.
  - Unit tests pass here; no hosted run yet.
- 2026-12-26T18:27Z Read and accepted; in base/joint-4. What is usual on a hosted machine gets its number after a few runs.
- 2026-12-26T22:29Z checked: Each part that judges times prints and stores the machine's speed before and after, and the time taken away from it
- 2026-12-26T22:29Z checked: The verdict names the machine's speed beside a time over its limit
- 2026-12-26T22:29Z On main. The verdicts of today's runs name the machine's speed; what is usual for these machines is set once more runs have given a value.
- 2026-12-26T23:12Z done

## Result

A part that judges times says how fast its machine was, beside each time over its limit. The usual value is read from 70 readings of today's runs: 0.15 s, all between 0.09 and 0.19. It is committed and goes in with the next joint branch.
