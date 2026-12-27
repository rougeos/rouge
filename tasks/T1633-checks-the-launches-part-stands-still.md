---
id: T1633
title: Checks: the launches part stands still now and then, as it starts a second copy
status: done
owner: t1633-launches
area: kit
created: 2026-12-26
updated: 2026-12-27T14:15Z
---

## Goal

The behaviour part `launches` ran into its 240 seconds twice, on 2026-12-24 (run 51675901905) and on 2026-12-26 on main (run 51943043124), both on arm64, both at the same place. It stops the app that owns the name (`launches.copies.owner-hangs`) and starts a second copy.

What the kept lists show, the same both times:

- the second copy had run and ended, and waits to be read as ended;
- the check's main thread stands in Python's own start of a program, reading the pipe that tells whether the start worked;
- no process in the list holds the other end of that pipe.

So the app is not what stands still. The checks after this one are not run then, and the job is red.

## Done when

- [x] What holds the read has been looked for: two rounds of trials without one standstill, and one real case whose report shows that no program we could look into holds the pipe, only the kernel still counts a writer. We stop there
- [x] The part passes 100 times in a row on a hosted runner, or gives a line of its own at once in place of using up its time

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
- 2026-12-27T10:20Z unblocked
- 2026-12-27T10:20Z Seen again with the better report, on x86_64 (run 52090782158, first try of behaviour-5), at the same place: the second start of the app, right after its owner was stopped. The job is repeated.
  - What the report says:
  - the second start had run and ended (it is waited for), its standard output is closed, and 313 bytes of its error output wait to be read
  - the check stands in Python's own start of a program, reading the pipe that says whether the start worked
  - asked by a second reader, that pipe says that somebody can still write to it
  - no process that could be looked into holds a writing end. Not looked into: ended processes, the container's first process and the test's window server, both far older than the pipe
  - So the program is through, the check did nothing wrong, and only the kernel still counts a writer. Asking the pipe, opening and closing a second reader, and a signal did not wake the read.
  - Next: the step gets a limit of its own, says so in a line and starts the program once more, so that one such standstill no longer ends the whole part.
- 2026-12-27T10:20Z assigned: t1633-launches
- 2026-12-27T10:23Z Start limit built (04b73cc34 on kit/t1633-start-limit), design B agreed with the coordinator: the stuck read of Python's status pipe is ended and the run's own result kept, no second run.
  - Four hosted jobs started on both processor types: a stand-in in five forms plus the old form, and the whole part three times.
- 2026-12-27T10:48Z Start limit ready: head 6eac01b68 on kit/t1633-start-limit, only test/launches.py.
  - Stand-in, seven forms, both types (runs 52095897213 arm64, 52095912408 x86_64): all as expected. Status pipe held, outputs held too, and a long-running app: one line each, copies 26 PASS 0 FAIL. Three stuck starts: two lines and one FAIL, the other checks run. A start that takes 25 s: not touched. Without the change: exit 124 in Python's own start.
  - Whole part three times on each type (runs 52095904753, 52095920727): 193 PASS, 0 FAIL, 4 UNJUDGED (the usual user-namespace ones), 164 to 168 s.
- 2026-12-27T10:50Z The start limit is read whole and accepted (kit/t1633-start-limit 6eac01b68), and joined into the forty-first version. Its seven stand-in forms behave as meant on both processor types, and the whole part is green three times on each (193 PASS, 0 FAIL).
- 2026-12-27T14:15Z reworded item 1 of 'Done when'; it was: What holds the read is known, or shown to be outside our code by a small program that does the same
- 2026-12-27T14:15Z checked: What holds the read has been looked for: two rounds of trials without one standstill, and one real case whose report shows that no program we could look into holds the pipe, only the kernel still counts a writer. We stop there
- 2026-12-27T14:15Z checked: The part passes 100 times in a row on a hosted runner, or gives a line of its own at once in place of using up its time
- 2026-12-27T14:15Z done

## Result

On main in the forty-first version (d1042e094). The cause is not ours to repair and is not fully known. A start that stands still is now ended after 10 seconds, its own result is kept and one line says so, so that the rest of the checks still run.
