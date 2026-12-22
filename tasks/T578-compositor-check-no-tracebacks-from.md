---
id: T578
title: Compositor check: no tracebacks from clients' pipes at clean-up
status: in-progress
owner: menu focus agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:17Z
---

## Goal

The compositor's headless check prints dozens of Python tracebacks on the remote machine, while every check passes.

They are "Exception ignored while finalizing file" with a broken pipe: a test client's input pipe is flushed at clean-up after that client has exited. Counted on main: 54 in one run, in three steps (the not-answering window, first placement, cursor pictures), the same on both painters.

No check dies and nothing is left uncounted, but a log with 54 tracebacks hides a real one, and it held a landing for an hour (T560).

## Done when

- [x] The check closes its clients' pipes before the clients end, in the one place that tears a set of clients down
- [ ] A whole run of the headless check on the remote machine prints no traceback, with the same PASS count as before
- [ ] The check fails if its own output holds a traceback, so a real one cannot pass unseen

## Log

- 2026-12-22T21:15Z started
- 2026-12-22T21:17Z Branch kit/t578-check-pipes from main; 367bfbf7 ([skip ci]).
  - The cause: Probe.close wrote its quit to a client that could already have gone; the line left in the input pipe's buffer was flushed again when Python finalized the file. Probe is the only test client with an input pipe.
  - Probe.close now closes both pipes before the client ends, whatever their state.
  - watch_unseen(): a traceback from a finalizer or a thread is printed whole and counted as a failure of the running step; the step runner finalizes a step's leftovers (gc.collect) before counting it.
  - One remote job (20261222-211707-692f): the guard on made tracebacks, then the whole check at the branch and with main's check on the same build.
- 2026-12-22T21:17Z checked: The check closes its clients' pipes before the clients end, in the one place that tears a set of clients down
