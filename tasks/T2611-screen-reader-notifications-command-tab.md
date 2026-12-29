---
id: T2611
title: Screen reader: notifications, Command-Tab, the installer's disks and eight smaller places say what is needed
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:23Z
parent: T2602
---

## Goal

From the audit of 2026-12-29 (T2602). The ones that matter most: every disk in the installer is just "Choose", so a person does not hear which disk they are about to erase; a notification's text is never said; Command-Tab says nothing.

## Done when

- [ ] Each of the rows 4, 5, 7 to 9 and 12 to 16 of the audit is heard as its column 'needed' says, with Orca on a hosted machine
- [ ] Each has a check that is red without the change; nothing looks different on the screen

## Log

- 2026-12-29T12:11Z started
- 2026-12-29T12:18Z rows 4,5,7,8,9,12,13,15,16 changed on kit/t2611-reader-shell (0cb244ede9, five commits); hosted jobs gh-52519008028 (arm64: checks, then red on base sources) and gh-52519030657 (x86_64: checks and Orca walk) running
- 2026-12-29T13:27Z Head 858d8ed5bd on kit/t2611-reader-shell. Rows 4, 5, 7, 8, 9, 12, 13, 16 heard as needed with Orca 50.3; row 15 now says Battery but still twice as the column opens; row 14 left (see report). gh-52519008028 (arm64): 242 PASS 0 FAIL, 18 red on base sources. gh-52519030657 (x86_64): 242 PASS, 8 places walked. gh-52528031776: 101 PASS, walk.
- 2026-12-29T13:38Z Read by the coordinator and accepted; in the 73rd build's branch. Eight of the ten rows are heard as the audit asks. Left: a warning in the question card is read twice (row 14), and the battery's sentence twice as the column opens (row 15).
- 2026-12-29T13:38Z assigned: kit-coordinator
- 2026-12-29T15:23Z On main with the 73rd build (038043d043). Left: a warning in the question card is read twice (row 14), and the battery's sentence twice as the control center opens (row 15).
