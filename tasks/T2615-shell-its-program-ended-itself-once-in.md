---
id: T2615
title: Shell: its program ended itself once in an image test
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:07Z
---

## Goal

In one run of the image's tests (main, 95a99f198c, the 70th desktop build, test G7 on x86_64) the program of the menu bar, dock and launcher ended with SIGABRT. The three runs of the next image did not have it.

What is known: the end was asked for by the program itself, through the C library's `abort`; the compositor sends no such signal. The memory file was cut at 1.6 of 2.65 GB and has no stack of the thread that ended. The test kept no line of the shell's log. So the cause cannot be read from this case.

A second case is needed, with a whole memory file and the last lines of the log. Apps that crashed as the desktop went away or came back were repaired in T1583; whether this is of that kind is not known.

## Done when

- [ ] The place in the code that ends the shell is known, from a stack or from its last lines in the log
- [ ] The cause is repaired, or a check shows that it is gone, and an image test has run without it

## Log

- 2026-12-29T12:49Z The base adds both to the image test (image 28): memory files are kept whole, and a red 'none of our programs crashed' brings the last 200 log lines of that process beside its stack. This task waits for a second case with those.
- 2026-12-29T13:38Z From the base's coordinator: a likely reason for the empty stack, not proven. A program that writes its core is silent, and the compositor ends a silent piece of the shell with SIGKILL, in the middle of its core. A crash planted and killed so gives the same empty stack.
  - The repair is Kit's: a piece whose /proc/PID/status says CoreDumping: 1 is not killed, for 30 s at most (shell.rs, the launcher, lock_program.rs, paused.rs).
- 2026-12-29T13:45Z started
- 2026-12-29T13:45Z Kit agent: the repair is being written on kit/t2615-core-kill. Only the shell's pieces and the compositor's exit can cut a core; the typing method writes none (its core limit).
- 2026-12-29T13:46Z Committed 668747c536 on the branch. Hosted jobs started: gh-52533959739 (arm64: unit tests, steps, planted faults) and gh-52533993399 (x86_64).
- 2026-12-29T14:07Z First hosted runs: unit tests 726 passed on both, all other steps green, one mistake of the new step itself, repaired (a3f86653f2). On arm64 the planted faults turn each new check red. A hosted runner does hold a real program in its core (CoreDumping: 1 seen for 1.7 s for 1.5 GB). Second runs started: clippy, the steps again, the program without test hooks.
