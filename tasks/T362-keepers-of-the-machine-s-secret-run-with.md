---
id: T362
title: Keepers of the machine's secret run with core dumps off
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T23:33Z
---

## Goal

A keeper of the machine's secret never leaves its answer in a core dump.

Today the dispatcher (machine-secret) starts a keeper with no limit on core dumps. A keeper that crashes while it holds the answer could leave it in a dump on the disk, where someone with the disk reads it. Found by both outside readings of the Mac keeper (T324), 2026-12-21.

The fix belongs in the dispatcher, once for every keeper: it runs itself and each keeper with core dumps off.

## Done when

- [ ] The dispatcher and every keeper it starts run with the core limit at zero, proved by a test keeper that reads its own limit
- [ ] A keeper that is made to crash in the integrity test leaves no dump

## Log

- 2026-12-21T23:31Z started
- 2026-12-21T23:33Z Worktree and branch base/keeper-coredump made from origin/main.
  - Read at our versions: Linux 7.3.8 fs/coredump.c and systemd 261.5 (freedesktop-sdk 26.08.6 builds it with coredump on, no image file of ours changes core_pattern).
  - Kernel: for a piped core_pattern, coredump_pipe() sets the limit to infinity (only a limit of 1 stops it); the limit is passed to the handler as %c.
  - systemd 261.5 sysctl.d/50-coredump.conf pipes to systemd-coredump; save_external_coredump() stores nothing when %c is below a page, and then no stack trace and no core in the journal (coredump-submit.c).
  - So a zero limit should be enough on our image; to be proved on a real crash in the VM.
