---
id: T362
title: Keepers of the machine's secret run with core dumps off
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T00:14Z
---

## Goal

A keeper of the machine's secret never leaves its answer in a core dump.

Today the dispatcher (machine-secret) starts a keeper with no limit on core dumps. A keeper that crashes while it holds the answer could leave it in a dump on the disk, where someone with the disk reads it. Found by both outside readings of the Mac keeper (T324), 2026-12-21.

The fix belongs in the dispatcher, once for every keeper: it runs itself and each keeper with core dumps off.

## Done when

- [x] The dispatcher and every keeper it starts run with the core limit at zero, proved by a test keeper that reads its own limit
- [ ] A keeper that is made to crash in the integrity test leaves no dump

## Log

- 2026-12-21T23:31Z started
- 2026-12-21T23:33Z Worktree and branch base/keeper-coredump made from origin/main.
  - Read at our versions: Linux 7.3.8 fs/coredump.c and systemd 261.5 (freedesktop-sdk 26.08.6 builds it with coredump on, no image file of ours changes core_pattern).
  - Kernel: for a piped core_pattern, coredump_pipe() sets the limit to infinity (only a limit of 1 stops it); the limit is passed to the handler as %c.
  - systemd 261.5 sysctl.d/50-coredump.conf pipes to systemd-coredump; save_external_coredump() stores nothing when %c is below a page, and then no stack trace and no core in the journal (coredump-submit.c).
  - So a zero limit should be enough on our image; to be proved on a real crash in the VM.
- 2026-12-21T23:35Z Host tests written first (os/tests/test_machine_secret.py): a keeper that records its own core limit, for probe, derive (key and legacy-key), describe and clear, the same through a variant's keeper, and the program's own limit after main.
  - Seen failing on main's code, locally: 3 failures, the keeper and the program at the tester's limit (unlimited/unlimited), not 0/0.
- 2026-12-21T23:37Z Pushed a215e7ab to base/keeper-coredump: the tests alone, expected to fail ([integrity:MS3] [lint]).
  - New integrity test MS3 in the machine group (os/tests/keeper-dump-guest.sh).
- 2026-12-21T23:45Z The fix, in the dispatcher only: machine-secret sets its core limit to 0/0 first thing in main, and call() sets it again in each keeper's child before the exec.
  - Host tests pass with it, locally (91 tests); test_variant_check.py passes too.
  - Waiting: run 50926878660 (tests alone, expected red) and a VM of my own from main's run 50915238670 to read core_pattern and crash a keeper by hand.
  - A first 'mac-vm make' failed: another agent made a VM from the same run at the same minute, and the tool's Linux work folder is per run (/var/tmp/mac-vm-RUN), so both broke. Told the coordinators; re-running.
- 2026-12-22T00:13Z Read on a running TEST image (aarch64, main's run 50915238670, in a VM of my own):
  - kernel.core_pattern pipes to systemd-coredump; systemd-coredump.socket active; Storage default (external); debug.exception-trace 0, kernel.print-fatal-signals 0.
  - rouge-machine-area.service runs with LimitCORE infinity/infinity, so a keeper it starts could dump today.
  - MS3's script by hand, main's dispatcher: the keeper's limit unlimited, a 850 KB dump kept under /var/lib/systemd/coredump holding the marker 1024 times. Fails as expected (keeper-limit-zero, no-dump-kept, handler-saw-the-crash: no).
  - The same with the fixed dispatcher bound over /usr: limit 0/0, 'Resource limits disable core dumping', Storage none, no file, marker not in the journal. All six results yes; the control still dumps.
  - The real tpm2 keeper through the fixed dispatcher: probe, describe, a 32-byte key, the area restarts and opens.
- 2026-12-22T00:14Z Run 50926878660 (tests alone, a215e7ab): red as expected.
  - lint x86_64: the 3 new host tests fail (keeper's limit -1/-1, i.e. unlimited).
  - MS3 on x86_64: the control dumps with the marker; through machine-secret the keeper's limit is unlimited and its dump is kept (keeper-limit-zero, no-dump-kept, handler-saw-the-crash: no).
  - Pushed e2bdc6b2: the fix, docs (sealing.md 5.5, hardware-variant.md keeper rules), MS3 with a real fault. Full run 50932989445.
- 2026-12-22T00:14Z checked: The dispatcher and every keeper it starts run with the core limit at zero, proved by a test keeper that reads its own limit
