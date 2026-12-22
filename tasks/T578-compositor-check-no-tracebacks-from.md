---
id: T578
title: Compositor check: no tracebacks from clients' pipes at clean-up
status: in-progress
owner: menu focus agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:15Z
---

## Goal

The compositor's headless check prints dozens of Python tracebacks on the remote machine, while every check passes.

They are "Exception ignored while finalizing file" with a broken pipe: a test client's input pipe is flushed at clean-up after that client has exited. Counted on main: 54 in one run, in three steps (the not-answering window, first placement, cursor pictures), the same on both painters.

No check dies and nothing is left uncounted, but a log with 54 tracebacks hides a real one, and it held a landing for an hour (T560).

## Done when

- [ ] The check closes its clients' pipes before the clients end, in the one place that tears a set of clients down
- [ ] A whole run of the headless check on the remote machine prints no traceback, with the same PASS count as before
- [ ] The check fails if its own output holds a traceback, so a real one cannot pass unseen
