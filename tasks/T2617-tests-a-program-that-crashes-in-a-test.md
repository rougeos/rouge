---
id: T2617
title: Tests: a program that crashes in a test leaves its whole stack and its last lines
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

When one of our programs crashes during a test of the system, the test's results should be enough to say why.

- In the test and development images the saved memory of a crash is not cut short.
- The results hold the last lines of each crashed program beside its stack. Where a stack cannot be read, one line says so and why.
- The product image's settings stay as they are.

## Log

- 2026-12-29T12:59Z started
- 2026-12-29T12:59Z The results now give a crashed program its last 200 lines and say why a stack is unreadable; host tests seen red. No size limit cut the core in the failed run; a planted crash in a virtual machine is being tried.
- 2026-12-29T13:29Z Tried in a virtual machine: whole, killed-while-writing and no-core crashes each give their lines and the right word. A process killed while its core is written leaves what the failed run showed; no setting is changed, as none cut it. Ready to be read.
- 2026-12-29T13:31Z A crash that nobody asked for now shows the last 200 lines of the program, and says when its record was cut short and by what. In the twenty-eighth joint branch.
  - The likely reason for the empty record of 28 December: the program was ended from outside while it was still writing it. The desktop's coordinator has the details.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
