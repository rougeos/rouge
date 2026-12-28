---
id: T2052
title: Plain tests: those that wait for a file's change are red on a busy Mac
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T21:21Z
---

## Goal

The plain tests on the Mac are red now and then, in a different place each time. It is always a test that writes a file and waits for the program to notice. Alone, the same test passes. On the workflow's machines they are green.

Seen on 2026-12-27 on one tree: the reports' folder ("a report changed: not within 3000 ms"), a choice of the computer's kept late (60 s), and the network's state after its file went. In the repeat those passed, and the network's folder that comes and goes was red once.

It costs a second look at every landing. And if the system's word of a change can come this late, an app shows an old state for as long, so the wait itself is worth measuring.

## Done when

- [ ] The tests of the accounts', the network's and the computer's state files, of the standard folders and of the reports' folder pass ten times in a row on a Mac under load, and as fast as today on an idle one
- [ ] Each still fails when the change it waits for never comes, seen once for each
- [ ] What was slow is written down with a measurement: the system's word of a change, or our own pause before reading

## Log

- 2026-12-27T19:03Z Four more tests that wait for a file's change failed once on the Mac under load and pass alone: accountsList (a file that goes; the folder that comes again), network (no file; the new folder), folderCache (a mutation during a shared read).
  - On the Mac the system's file-events service is behind; on Linux the hosted runs are green. Judged there.
- 2026-12-27T20:22Z One more: first-rows.off counts how many frames the app draws, and a slow machine drew two, as many as are always asked about (red once, in the base's run 52162628015; four in seven earlier ones). Repair on kit/check-first-rows: six frames of its own before the count. Its trial has a slow start put in, with the old count and the new.
- 2026-12-27T20:36Z The first-rows check's repair is proven in gh-52166258428: 5 of 5 green, green with a start in which all comes at once, red there with the old count, and red with the fault that the check is for. It comes with the forty-fifth.
- 2026-12-27T21:04Z More plain tests that wait for a file's change and fail now and then on a busy Mac: Files' "entry details follow edits on the same listing" (2 of 4 tries) and "a mutation during a shared read", and the board's "a folder removed and made again is followed" (1 of 3). The first failed once of three times alone as well.
- 2026-12-27T21:21Z The first-rows check's repair is on main with 95865a3af. The plain tests that wait for a file's change are what is left.
