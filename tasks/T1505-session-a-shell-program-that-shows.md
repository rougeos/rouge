---
id: T1505
title: Session: a shell program that shows nothing holds every start for two seconds
status: in-progress
owner: t1505-quiet-piece
area: kit
created: 2026-12-24
updated: 2026-12-24T21:19Z
---

## Goal

A session is ready as soon as its shell is in, on every start.

Today every start of the session on our image waits the full bound of 2 seconds before it says it is ready. The compositor waits for each program in the shell's folder to show a surface, and the power service (`rouge-power`, started from `/usr/share/rouge/shell.d/rouge-power.shell`) never shows one: it is not a window, it only listens.

The sign-in screen (T1306) will bring the session to the front when it says it is ready, so a person would wait for this at each sign-in.

## Done when

- [ ] A piece can say in its `.shell` file that it shows nothing, and the session does not wait for it
- [ ] The power service's file says so (area os: `os/services/power/rouge-power.shell`)
- [ ] On the test PC no start of the session ends at the bound

## Log

- 2026-12-24T21:10Z assigned: t1505-quiet-piece
- 2026-12-24T21:12Z started
- 2026-12-24T21:12Z Branch kit/t1505-quiet-piece a164a1d4c: shows = yes|no in a piece's file, READY=1 does not wait for shows = no; unit tests, three cases in session_ready, README.
  - The count is ReadyWait.waiting in shell.rs; only the bound's warning and ready_in read it, so the piece starts as not waited for. All pieces quiet: READY=1 at once.
  - Hosted job with unit tests, clippy, the step and two faults is starting.
- 2026-12-24T21:12Z The base's part: `shows = no` goes into `os/services/power/rouge-power.shell` in the same change as the first pin of a desktop build that knows the word, not before: an older compositor refuses a file with a word it does not know.
- 2026-12-24T21:19Z Hosted job gh-51667812416: 350 unit tests pass, clippy clean, session_ready 56 PASS 0 failed with both renderers.
  - Fault word-not-looked-at: 8 failed. Fault one-word-for-all: 6 failed. Whole desktop run (with x86_64) started next.
