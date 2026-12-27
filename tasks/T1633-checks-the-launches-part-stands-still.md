---
id: T1633
title: Checks: the launches part stands still now and then, as it starts a second copy
status: in-progress
owner: t1633-launches
area: kit
created: 2026-12-26
updated: 2026-12-27T03:55Z
blocked: Not reproduced in 193 full runs of the part. The better report goes to main with the thirty-seventh; the next standstill on a real run says whether anybody still holds the pipe.
---

## Goal

The behaviour part `launches` ran into its 240 seconds twice, on 2026-12-24 (run 51675901905) and on 2026-12-26 on main (run 51943043124), both on arm64, both at the same place. It stops the app that owns the name (`launches.copies.owner-hangs`) and starts a second copy.

What the kept lists show, the same both times:

- the second copy had run and ended, and waits to be read as ended;
- the check's main thread stands in Python's own start of a program, reading the pipe that tells whether the start worked;
- no process in the list holds the other end of that pipe.

So the app is not what stands still. The checks after this one are not run then, and the job is red.

## Done when

- [ ] What holds the read is known, or shown to be outside our code by a small program that does the same
- [ ] The part passes 100 times in a row on a hosted runner, or gives a line of its own at once in place of using up its time

## Log

- 2026-12-27T01:16Z Seen again on x86_64 in main's run 52032951670, at the same place: after the check of the rate of all copies, as the next one starts a program. The job is repeated.
- 2026-12-27T02:29Z assigned: t1633-launches
- 2026-12-27T02:29Z Seen three more times on 2026-12-27: on main on arm64 (run 52038279700; green when repeated), on main on x86_64 (52032951670), on a branch on arm64 (52039754426). Always after the same line. It has an agent now.
  - The kept list of the arm64 run: the check holds the reading ends of three pipes, and no process that the list could read holds a writing end.
- 2026-12-27T02:30Z started
- 2026-12-27T02:32Z Reporter in launches.py extended (a9a4e96fa on kit/t1633-launches). Eight hosted jobs started, both processor types: the copies part in a loop, and a pure-Python model of the stuck step in six lanes.
- 2026-12-27T03:10Z Round 1, no standstill. The copies part alone: 300 runs (150 per processor type), 0 stuck. The pure-Python model of the step: about 252,000 program starts per type, 0 stuck. Runner kernel 7.0.0-1020-azure, Python 3.14.11. The report's self-test told both pipe cases apart.
  - Round 2 started: 12 jobs running the whole part up to the end of copies, through tee as behaviour.sh does.
- 2026-12-27T03:54Z Round 2, no standstill: the whole launches part up to the end of copies ran 193 times on both processor types, 0 stuck. Cause not known after two rounds, so the work stops here.
  - The new stuck report (f336f65ca on kit/t1633-launches) was tried in run 52053094153: it told a pipe with no writer from one with a hidden writer, and the copies part passed 26 and failed 0 with the report written in the middle of it.
  - Nothing is repaired. The next standstill in a real run will say, with this report, whether anyone holds a writing end and which step let the read go on.
- 2026-12-27T03:55Z blocked: Not reproduced in 193 full runs of the part. The better report goes to main with the thirty-seventh; the next standstill on a real run says whether anybody still holds the pipe.
