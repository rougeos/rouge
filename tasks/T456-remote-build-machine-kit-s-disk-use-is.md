---
id: T456
title: Remote build machine: kit's disk use is bounded by the tool, not by hand
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T10:46Z
---

## Goal

On 2026-12-22 the remote build machine refused a kit job: 14 GB free, and no run starts under 15. Every agent's quick Linux check goes through that machine, so all of them were stopped at once.

Measured by the coordinator: kit used 62 GB there, against the 30 GB that kit/docs/remote.md says it keeps to.

- Each of the two slots held 24 to 25 GB: 14 GB of folders that agents' runs had left under the slot's build/ (cargo output folders and renderer checkouts of tasks finished days ago), 8 GB of the framework's target, 2 GB of the compositor's.
- kit's shared folder held 13 GB, of which cargo's home is 12.5 GB where the document says about 1.

The coordinator removed by hand the cargo output folders and old renderer checkouts of finished tasks (16 folders): free disk went from 14 to 27 GB. That is a clean by hand, not a fix: nothing stops it filling again.

## Done when

- [ ] The tool keeps kit within a stated bound by itself: a slot's build/ leftovers older than a few days are removed before a run (or a run's own scratch is removed when it ends), and cargo's home is bounded.
- [ ] remote list prints kit's own use beside the free disk, and kit/docs/remote.md states the true figures.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T10:02Z To check when this starts: test output left under kit/tests/results in the remote machine's second job slot. The fonts agent removed 760 MB of its probe output from the first slot on 2026-12-22 and could not look at the second, since the tool does not let a job pick its slot.
- 2026-12-22T10:04Z A fault in the run-reading tool to fix with this task (found by the command system's agent): while a branch's arm64 jobs run, 'ci status' prints 'x86_64 not run on this branch: nothing architecture-specific changed' even when the plan job said the x86_64 jobs will run. It judges by the at-once x86_64 build job, which is always skipped on a branch, and the after-arm64 build is not listed until the arm64 tests end.
  - It should read the plan job's own answer, or say 'x86_64 after arm64' while that job can still come.
- 2026-12-22T10:46Z started
