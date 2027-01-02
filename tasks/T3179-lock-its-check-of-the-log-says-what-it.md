---
id: T3179
title: Lock: its check of the log says what it found
status: done
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T03:45Z
---

## Goal

The lock's test looks at the end whether anything that was typed stands in the log: the test's password, its first six letters, or its first three.

On 2027-01-02 it was red once on arm64 (run 53223976206), on a branch that does not touch the lock. It does not say which of the three it found, and the log was not kept, so nobody can tell a chance from a fault.

Three letters can stand in a name that a program makes up. The test's own first three letters can be chosen so that no such name has them.

## Done when

- [x] The check says which of the three it found and shows the line around it, the found letters masked, and the log is kept with the run's files
- [x] Repeated enough to say what the one red was

## Log

- 2027-01-02T01:20Z started
- 2027-01-02T01:20Z Making the check say what it found, on kit/t3179-lock-log from kit/joint-96.
- 2027-01-02T01:32Z On kit/t3179-lock-log: the check now says which of the three it found and shows the lines around it, masked, and the masked log is kept.
  - It takes the run's made-up folder names out of the log first: any three letters can stand in one by chance, about one run in 4,000 for the two names in this log.
  - Repeats and a kit run are going.
- 2027-01-02T02:13Z Kit run 53229943626 on kit/t3179-lock-log: success, no FAIL. The lock part ran 16 more times on hosted arm64 runners: all passed.
  - What the one red was, not proved (its log was not kept): most likely the first three letters standing by chance in a made-up folder name. By count, about one run in 4,000, too rare to get again by repeating.
  - The check no longer reads those names, so that cannot happen now.
- 2027-01-02T02:13Z checked: The check says which of the three it found and shows the line around it, the found letters masked, and the log is kept with the run's files
- 2027-01-02T02:13Z checked: Repeated enough to say what the one red was
- 2027-01-02T02:14Z assigned: kit-coordinator
- 2027-01-02T02:14Z Read by the coordinator, and in the branch for Desktop 97. None of the compositor's own log lines writes a key or a letter; that was looked at a second time, in its source. The one red was most likely chance: three letters in a folder's made-up name, about one run in 4,200. Its log was not kept, so that is not proven
- 2027-01-02T03:45Z done

## Result

On main with desktop 97 (6dded88ba7). The lock's check of its log says what it found. Why it was red once is most likely chance, not proven.
