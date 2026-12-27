---
id: T1983
title: Several people: what one person's program can read about another's
status: in-progress
owner: t1983-proc-list
area: os
created: 2026-12-27
updated: 2026-12-27T17:11Z
parent: T1940
---

## Goal

Once two people are signed in at the same time, a program of one should learn as little as possible about the programs of the other.

What an app of one person can learn about another's programs is checked on an image, and an app learns nothing about them that the check's list does not have.

It lands before a second sign-in is offered to anybody.

## Done when

- [ ] What a program of one person can read about another's is listed from an image
- [ ] Every service that has to look at other people's programs keeps its view, because nothing is hidden from it
- [ ] A test on every image holds the list
- [ ] An administrator still sees what runs, as root

## Log

- 2026-12-27T14:57Z assigned: t1983-proc-list
- 2026-12-27T14:58Z started
- 2026-12-27T14:58Z Started. Worktree on base/proc-list from origin/main; reading the sources for the list and how G27 is built.
- 2026-12-27T15:03Z G28 written (os/tests/proc-view-guest.py): what a program of one person can read about another's is listed and checked, and each program that looks at other people's is tried. Pushed to base/proc-list; run 52127054396 (group people only) started.
- 2026-12-27T15:33Z Run 52127054396 green: G28's list holds on the image. One thing to tell apart after a sign-in, so a second run with a control round is pushed.
- 2026-12-27T16:05Z Run 52130815307: G28's first part holds; its trial rounds are recorded. The trial found something the proposed way does not yet handle at a sign-in; details are with the coordinator. base/proc-list at c5df6a114, test only, nothing of the image changed.
- 2026-12-27T16:10Z Goal and items 2 and 4 reworded (coordinator). The check is now of what an app and a dev environment can learn: base/app-view, a fresh branch from main, run 52135439245.
- 2026-12-27T16:10Z reworded the goal; it was:
  - Once two people are signed in at the same time, a program of one should learn as little as possible about the programs of the other.
  - What a program of one person can read about another's is listed first, on an image. Then the system shows each person only what is theirs, and the services that have to look at everybody's programs keep their view.
  - It lands before a second sign-in is offered to anybody.
- 2026-12-27T16:10Z reworded item 2 of 'Done when'; it was: Every service that has to look at other people's programs is named and still works, each shown on an image
- 2026-12-27T16:10Z reworded item 4 of 'Done when'; it was: An administrator still has a way to see what runs
- 2026-12-27T16:37Z Run 52135439245: the check ran; the container did not start as the test set it up. That is fixed and a new run started.
- 2026-12-27T17:02Z Run 52138845616: the check of base/app-view (3935c62d5) runs whole. It is not green yet; details are with the coordinator. Not to be merged as it stands.
- 2026-12-27T17:11Z The check runs on an image and is made well: it finds what it looks for where nothing hides it, and turns red when the image's permission list is opened.
  - What comes with an app's right to use the network is counted here and decided in T2143, before a second sign-in is offered.
- 2026-12-27T17:11Z Coordinator's decision: a fourth view, an app without the right to use the network, judged by its list; what comes with that right is counted and decided in T2143. Pushed to base/app-view; run started.
