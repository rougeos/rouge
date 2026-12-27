---
id: T1830
title: System package: the accounts of the computer, for Settings
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T23:01Z
parent: T1813
---

## Goal

Settings shows the people who use the computer and changes their accounts. The base offers a file to read and a socket to ask (T1813); this is the part between them and the app.

The apps' coordinator tried ten cases with two windows. When rights changed, both windows took their edits away. When an older reading arrived late, it brought back a row that had been hidden and a wrong count.

Example: an administrator has Settings open twice, and somebody takes the right away from them. Both windows lose the other people's rows at once, and a slow earlier reading does not bring them back.

A password goes to these calls through the field of T1825, never through the app's code. It starts when the base's interface file is on main.

## Done when

- [ ] The package reads the accounts file as one reading for every window of an app; a missing, unreadable or half-known file is unknown and takes the old rows with it
- [ ] An answer of an earlier reading, or of a watch that has ended, never replaces a newer one; seen red
- [ ] Each call of the base's interface is there with its answers: done, refused with its reason, not known; nothing is sent again by itself and no time limit of ours cuts a removal short
- [ ] A stand-in for tests; the tests read the base's own interface file

## Log

- 2026-12-26T23:01Z Settled by the base's coordinator, before any code: where the reader's own record or rights cannot be read, or the new file cannot be written, the old file is taken away. A file that is there has exactly one row marked as the reader's own. A revision is a whole number from 0 to 2^53 - 1. A file that breaks one of these counts as one that cannot be read.
