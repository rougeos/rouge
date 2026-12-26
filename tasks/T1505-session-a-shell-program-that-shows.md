---
id: T1505
title: Session: a shell program that shows nothing holds every start for two seconds
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T05:19Z
---

## Goal

A session is ready as soon as its shell is in, on every start.

Today every start of the session on our image waits the full bound of 2 seconds before it says it is ready. The compositor waits for each program in the shell's folder to show a surface, and the power service (`rouge-power`, started from `/usr/share/rouge/shell.d/rouge-power.shell`) never shows one: it is not a window, it only listens.

The sign-in screen (T1306) will bring the session to the front when it says it is ready, so a person would wait for this at each sign-in.

## Done when

- [x] A piece can say in its `.shell` file that it shows nothing, and the session does not wait for it
- [x] The power service's file says so (area os: `os/services/power/rouge-power.shell`)
- [x] On the test PC no start of the session ends at the bound

## Log

- 2026-12-24T21:10Z assigned: t1505-quiet-piece
- 2026-12-24T21:12Z started
- 2026-12-24T21:12Z Branch kit/t1505-quiet-piece a164a1d4c: shows = yes|no in a piece's file, READY=1 does not wait for shows = no; unit tests, three cases in session_ready, README.
  - The count is ReadyWait.waiting in shell.rs; only the bound's warning and ready_in read it, so the piece starts as not waited for. All pieces quiet: READY=1 at once.
  - Hosted job with unit tests, clippy, the step and two faults is starting.
- 2026-12-24T21:12Z The base's part: `shows = no` goes into `os/services/power/rouge-power.shell` in the same change as the first pin of a desktop build that knows the word, not before: an older compositor refuses a file with a word it does not know.
- 2026-12-24T21:19Z Hosted job gh-51667812416: 350 unit tests pass, clippy clean, session_ready 56 PASS 0 failed with both renderers.
  - Fault word-not-looked-at: 8 failed. Fault one-word-for-all: 6 failed. Whole desktop run (with x86_64) started next.
- 2026-12-24T21:34Z Ready to land: kit/t1505-quiet-piece 908e4895a. Whole desktop run 51668802744 with x86_64: 11 jobs success, 0 FAIL, 0 UNJUDGED, 180 of 180 compositor steps on each arch.
  - After landing, area os adds shows = no to rouge-power.shell (an older compositor would skip a piece with the unknown key).
- 2026-12-24T21:37Z Accepted by the coordinator: the code and its cases read whole, desktop run 51668802744 read by job (6,004 checks on each processor type, none failed, nothing unjudged). Both commits are on the fourteenth build's tree.
  - OS adds the word to its power service's file with the first image that holds this build, not before.
- 2026-12-24T21:37Z checked: A piece can say in its `.shell` file that it shows nothing, and the session does not wait for it
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-24T23:09Z On main in f45ac84ba; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
  - Open: the power service's file says it (item 2, the OS side's, with the first image that has this build), and no start on the test PC ends at the bound (item 3).
- 2026-12-24T23:10Z The word is on main (f45ac84ba, in Kit's fourteenth build). The power service's file gets it in the same change as the pin of that build, T1515: an older compositor refuses a word it does not know.
- 2026-12-25T05:19Z checked: The power service's file says so (area os: `os/services/power/rouge-power.shell`)
- 2026-12-25T05:19Z checked: On the test PC no start of the session ends at the bound
- 2026-12-25T05:19Z On the test PC with main's image (T1515): 22 starts of a session, each ready when the last part of the shell was in, none at the bound of 2 s.
- 2026-12-25T05:19Z done

## Result

No start of the session waits for a program that shows nothing
