---
id: T1108
title: Image tests: an answer from the serial console is framed, and a missing fact is not read as wrong
status: done
owner: t341 agent
area: os
created: 2026-12-23
updated: 2026-12-24T00:47Z
parent: T341
---

## Goal

An image test never fails because something beside an answer was read as part of it.

The tests in a VM read their facts through the serial console. Three times on 2026-12-23 a reading went wrong: twice in G3 the shell's prompt stood beside the answer, and once two lines of G8's figures were cut into each other in the machine's own journal.

A fact that is missing is not a fact that is false. The test says that it was not read, shows the answer, and is inconclusive.

## Done when

- [x] An answer stands between two marks, and nothing outside them is read as part of it: unit tests for a prompt before the first line and for an answer with no newline at its end
- [x] A fact a test asks for and the answer does not hold is reported as not read, with the answer beside it, and the test is inconclusive, never false; with a unit test
- [x] G6 holds the play set's apps back while the client on anvil is measured

## Log

- 2026-12-23T23:30Z started
- 2026-12-23T23:33Z Read the raw serial logs of the cases first. None was a line lost on the wire:
  - G3 on main (run 51381488367): the line with the fact is whole, with the prompt of the command before in front of it. The repair for that is on main since, and was not in the commit that run tested.
  - G3 in T341: a prompt after an output with no newline at its end.
  - G8: two trace lines cut into each other in the guest's journal, mended in T704.
  - The reader will send each answer between two marks with a checksum, which ends both kinds. The command runs once, into a file; only the file is sent again.
- 2026-12-23T23:36Z reworded the title; it was: Image tests: a lost line on the serial console is read again, not judged
- 2026-12-23T23:36Z reworded the goal; it was:
  - An image test never fails because a line of its own evidence was lost.
  - The tests in a VM read their facts through the serial console. Three times on 2026-12-23 a line was missing or cut by another one: the console's prompt in G3, a cut line of G8's figures, and G3 on main (run 51381488367), where the fact program was missing while the rest showed that all was right.
  - A fact that is missing is not a fact that is false. The reader should notice it, by a count or a sum of what was sent, and ask again.
- 2026-12-23T23:36Z reworded item 1 of 'Done when'; it was: A reading with a lost, cut or foreign line is noticed and read again, with a unit test for each
- 2026-12-23T23:36Z reworded item 2 of 'Done when'; it was: A fact still missing after that is reported as not read, never as wrong
- 2026-12-23T23:36Z reworded item 3 of 'Done when'; it was: The graphics and accounts tests use the one reader
- 2026-12-23T23:36Z Made smaller by the coordinator, and reworded: no line was ever lost, and the cases seen are repaired on main, so there is no checksum, no file in the machine and no reading again.
  - Written:
  - The marks and the command are one command to the shell, so its prompt cannot stand between them. This is in the one function all tests use, so every test has it with no change of its own.
  - G3 and G5 say "not read" and are inconclusive when a fact is missing. A check that had failed before still fails the test.
  - G6 holds the play set's apps back until its client is measured.
  - Unit tests: 54 pass, one of them with a real shell on a terminal.
- 2026-12-23T23:38Z Pushed 66569aeed, run 51465062233: integrity, updates and accounts, since all three read the console through the changed function.
- 2026-12-23T23:41Z The coordinator read the change and accepts it. An answer that was not read makes the test inconclusive, and that still ends the job red. It lands when run 51465062233 is read.
- 2026-12-24T00:44Z Run 51465062233 on 66569aeed is green: every integrity, updates and accounts job. Read in it:
  - The raw log of G3 has the shell's prompts before the begin mark, outside the answer.
  - G6's client is alone on the screen and fills 1.000 of its window; the screen was looked at.
  - G3 and G5 found every fact they asked for.
  - Ready to land.
- 2026-12-24T00:47Z checked: An answer stands between two marks, and nothing outside them is read as part of it: unit tests for a prompt before the first line and for an answer with no newline at its end
- 2026-12-24T00:47Z checked: A fact a test asks for and the answer does not hold is reported as not read, with the answer beside it, and the test is inconclusive, never false; with a unit test
- 2026-12-24T00:47Z checked: G6 holds the play set's apps back while the client on anvil is measured
- 2026-12-24T00:47Z Landed on main at 87eb2f712 with T756. Read by the coordinator: run 51465062233 and the difference.
- 2026-12-24T00:47Z done
