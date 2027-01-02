---
id: T3179
title: Lock: its check of the log says what it found
status: in-progress
owner: kit-t3132
area: kit
created: 2027-01-02
updated: 2027-01-02T01:32Z
---

## Goal

The lock's test looks at the end whether anything that was typed stands in the log: the test's password, its first six letters, or its first three.

On 2027-01-02 it was red once on arm64 (run 53223976206), on a branch that does not touch the lock. It does not say which of the three it found, and the log was not kept, so nobody can tell a chance from a fault.

Three letters can stand in a name that a program makes up. The test's own first three letters can be chosen so that no such name has them.

## Done when

- [ ] The check says which of the three it found and shows the line around it, the found letters masked, and the log is kept with the run's files
- [ ] Repeated enough to say what the one red was

## Log

- 2027-01-02T01:20Z started
- 2027-01-02T01:20Z Making the check say what it found, on kit/t3179-lock-log from kit/joint-96.
- 2027-01-02T01:32Z On kit/t3179-lock-log: the check now says which of the three it found and shows the lines around it, masked, and the masked log is kept.
  - It takes the run's made-up folder names out of the log first: any three letters can stand in one by chance, about one run in 4,000 for the two names in this log.
  - Repeats and a kit run are going.
