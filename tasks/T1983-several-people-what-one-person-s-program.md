---
id: T1983
title: Several people: what one person's program can read about another's
status: in-progress
owner: t1983-proc-list
area: os
created: 2026-12-27
updated: 2026-12-27T15:33Z
parent: T1940
---

## Goal

Once two people are signed in at the same time, a program of one should learn as little as possible about the programs of the other.

What a program of one person can read about another's is listed first, on an image. Then the system shows each person only what is theirs, and the services that have to look at everybody's programs keep their view.

It lands before a second sign-in is offered to anybody.

## Done when

- [ ] What a program of one person can read about another's is listed from an image
- [ ] Every service that has to look at other people's programs is named and still works, each shown on an image
- [ ] A test on every image holds the list
- [ ] An administrator still has a way to see what runs

## Log

- 2026-12-27T14:57Z assigned: t1983-proc-list
- 2026-12-27T14:58Z started
- 2026-12-27T14:58Z Started. Worktree on base/proc-list from origin/main; reading the sources for the list and how G27 is built.
- 2026-12-27T15:03Z G28 written (os/tests/proc-view-guest.py): what a program of one person can read about another's is listed and checked, and each program that looks at other people's is tried. Pushed to base/proc-list; run 52127054396 (group people only) started.
- 2026-12-27T15:33Z Run 52127054396 green: G28's list holds on the image. One thing to tell apart after a sign-in, so a second run with a control round is pushed.
