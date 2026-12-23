---
id: T362
title: Keepers of the machine's secret run with core dumps off
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T03:58Z
---

## Goal

A keeper of the machine's secret never leaves its answer in a core dump.

Today the dispatcher (machine-secret) starts a keeper with no limit on core dumps. A keeper that crashes while it holds the answer could leave it in a dump on the disk, where someone with the disk reads it. Found by both outside readings of the Mac keeper (T324), 2026-12-21.

The fix belongs in the dispatcher, once for every keeper: it runs itself and each keeper with core dumps off.

## Done when

- [x] The dispatcher and every keeper it starts run with the core limit at zero, proved by a test keeper that reads its own limit
- [x] A keeper that is made to crash in the integrity test leaves no dump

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
- 2026-12-22T01:15Z Full run 50932989445 on e2bdc6b2: success, every job that runs green (images and lint of both architectures, integrity's 7 groups, updates, accounts).
  - MS3 on x86_64 passes: the control's dump holds the marker 1024 times; through machine-secret the keeper's limit is 0/0, Storage none, no file, marker not in the journal. MS1, MS2, U3 pass too.
  - On x86_64 debug.exception-trace is 1 (the kernel's default there); it logs no registers on x86_64, and no 'segfault at' line was in the log for the ctypes fault.
  - Ready for the coordinator: the branch keeps base/keeper-coredump in base.yml's push branches, to be put back to main at the merge.
- 2026-12-22T01:15Z checked: A keeper that is made to crash in the integrity test leaves no dump
- 2026-12-22T01:17Z Coordinator: the agent's report read, and the branch's diff read by me (head e2bdc6b2): the dispatcher's change is two calls of setrlimit(RLIMIT_CORE, (0, 0)), first in main and again in each keeper's child; MS3 has a control (the same keeper started by hand keeps a dump with the marker). Full run 50932989445 green. Because it is a privileged program and the claim is a security one (a zero limit is enough with systemd-coredump as the handler), the diff and the claim are with both outside harnesses now, from an empty folder outside the repository, the project's name replaced
- 2026-12-22T01:26Z Coordinator: both outside readings are back (kept locally, with my rulings, under build/keeper-review/). Both accept the core of the fix. Taken, four rulings for one round:
  - M1: the consumer of the key is not covered: the machine area's own unit, its shell and the disk tool read the key with no core limit. The unit gets LimitCORE=0, as does every other reader of the key; MS3 judges it and a test lists the callers.
  - M2: the limit is lowered at the entry of call() in the calling process; preexec_fn goes (Python between fork and exec, outside the timeout).
  - M3: the notes made exact: what the crash handler still records from a process (command line, environment, names, paths), that clearing the dumpable flag does add something, the x86_64 fault line, the guarantee's conditions.
  - M4: MS3 judges the two kernel settings that would log registers.
  - Declined, with reasons in the rulings file: a limit of 1 instead of 0, turning off the fault line on x86_64, dropping capabilities for keepers.
  - The first reader again said what it had not inspected (the built image, the keepers, the unit's capability set); the second gave the consumer finding. The agent is resumed for the round; its pushes name their jobs, and the full run is shared with another small branch
- 2026-12-22T01:26Z Review round from the coordinator (four rulings, M1 to M4): the key's consumers, call() without preexec_fn, exact docs, MS3 judging the kernel's crash logging.
  - Merging origin/main first.
- 2026-12-22T01:29Z Rulings M1 to M4 done, checks first:
  - M1: rouge-machine-area.service gets LimitCORE=0 and its script ulimit -c 0 before it asks. The only reader of 'machine-secret key' in the repository is that script (the installer, the factory reset and the account service do not call it; the initramfs's machine ID uses tpm2_hmac directly, not machine-secret).
  - New host test class Callers: every file naming machine-secret is placed (a caller, or names it only); each caller has LimitCORE=0 and lowers its own limit first. Seen failing before the unit change.
  - M2: no preexec_fn; call() lowers its caller's limit at entry. New host test (a caller of call() without main ends at 0/0), run in a forked child; seen failing on the previous code.
  - M4: MS3 judges the unit at 0/0, print-fatal-signals 0 and exception-trace 0 on aarch64. By hand on main's aarch64 image: unit-limit-zero no; with the new unit, script and dispatcher bound over /usr: all eight results yes, the area restarts and opens.
  - M3: sealing.md 5.5, the keeper rule in hardware-variant.md and the docstring rewritten to the rulings.
  - Merged origin/main first. Pushed c69af0ff, named run [integrity:machine] [lint].
- 2026-12-22T02:15Z Named run 50945126063 on c69af0ff ([integrity:machine] [lint]): success.
  - lint x86_64: 94 host tests OK, the new Callers tests and the caller-of-call() test ran (not skipped).
  - integrity machine: U3, MS1, MS2, MS3 pass; MS3's eight results yes on x86_64 (unit 0/0, print-fatal-signals 0; exception-trace 1 there, judged on aarch64 only).
  - No full run from me, as asked: ready for the coordinator's combined full run.
- 2026-12-22T02:16Z Coordinator: this branch and the other small one (T362's core-dump fix, T373's fonts) are merged together on base/small-1 (2cb025b3, on main at 575b47a1) for one full run, pushed with no job named. I merge both on that run
- 2026-12-22T02:16Z Coordinator: the fix round read by me (c69af0ff): M1 to M4 as ruled. The machine area's unit has LimitCORE=0 and its script lowers its own limit; the only reader of the key is that script; call() lowers its caller's limit and preexec_fn is gone; the notes say what the handler still records. Narrow run 50945126063 green (lint with 94 host tests, the machine group with MS3's eight results).
  - The new callers test did its work at once: on the combined tree it failed on the Mac variant's keeper, landed tonight, which names the dispatcher's contract. It asks for no key, so I added it to the files that only name it; 94 of 94 pass.
  - No second outside round: what changed is the readers' own findings, each with its failing check first
- 2026-12-22T02:21Z Coordinator: the CI cuts (base/ci-cuts, 02725f95, its own full run 50945892855 green in 41.0 min) are folded into the combined branch with the fonts and the core-dump fix: base/small-1 at ec8222c7, one full run for the three, then one merge and one run of main. The run that had started on the two alone was replaced after ten minutes. Local checks on the merged tree: the workflows parse, lab-tag's and ci-plan's self-tests pass, the harness's and the dispatcher's host tests pass
- 2026-12-22T03:06Z Coordinator: on main at 5b85fe66 (merge of base/small-1), on full run 50953214811, green in 42.7 min; read in its logs: F1, MS3, T1a and T4a ran and passed. Main's own run follows; the branches and their cache entries are deleted after it
- 2026-12-22T03:58Z done
