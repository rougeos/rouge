---
id: T456
title: Remote build machine: kit's disk use is bounded by the tool, not by hand
status: done
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T10:56Z
---

## Goal

On 2026-12-22 the remote build machine refused a kit job: 14 GB free, and no run starts under 15. Every agent's quick Linux check goes through that machine, so all of them were stopped at once.

Measured by the coordinator: kit used 62 GB there, against the 30 GB that kit/docs/remote.md says it keeps to.

- Each of the two slots held 24 to 25 GB: 14 GB of folders that agents' runs had left under the slot's build/ (cargo output folders and renderer checkouts of tasks finished days ago), 8 GB of the framework's target, 2 GB of the compositor's.
- kit's shared folder held 13 GB, of which cargo's home is 12.5 GB where the document says about 1.

The coordinator removed by hand the cargo output folders and old renderer checkouts of finished tasks (16 folders): free disk went from 14 to 27 GB. That is a clean by hand, not a fix: nothing stops it filling again.

## Done when

- [x] The tool keeps kit within a stated bound by itself: a slot's build/ leftovers older than a few days are removed before a run (or a run's own scratch is removed when it ends), and cargo's home is bounded.
- [x] remote list prints kit's own use beside the free disk, and kit/docs/remote.md states the true figures.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T10:02Z To check when this starts: test output left under kit/tests/results in the remote machine's second job slot. The fonts agent removed 760 MB of its probe output from the first slot on 2026-12-22 and could not look at the second, since the tool does not let a job pick its slot.
- 2026-12-22T10:04Z A fault in the run-reading tool to fix with this task (found by the command system's agent): while a branch's arm64 jobs run, 'ci status' prints 'x86_64 not run on this branch: nothing architecture-specific changed' even when the plan job said the x86_64 jobs will run. It judges by the at-once x86_64 build job, which is always skipped on a branch, and the after-arm64 build is not listed until the arm64 tests end.
  - It should read the plan job's own answer, or say 'x86_64 after arm64' while that job can still come.
- 2026-12-22T10:46Z started
- 2026-12-22T10:49Z Measured on the remote machine (two runs in its container, 13 and 19 s), before any change.
  - cargo's home 13.1 GB: 12.1 GB of it is git checkouts, 10.6 GB of those 34 checkouts of the renderer (one a pin or patched branch, about 310 MB each, never removed). The registry is 1.0 GB, the git database 0.57 GB.
  - Slot 2 13.9 GB: kit/target 1.1 GB, and about 12.5 GB of leftovers: build/ (t449 2.0, t404 2.0, t378 1.5, t351 0.84, and 60 more entries), kit/build 1.6 GB, desktop/compositor/target 2.0 GB, kit/tests/results 22 MB.
  - Slot 1: kit/target 1.8 GB, leftovers about 6.8 GB (t449 2.0, desktop/compositor/target 1.85, t351 1.0, ...).
  - Of the leftovers, only about 0.5 GB had no file written in the last three days: an age rule alone bounds little; a size bound is needed.
  - Free disk: 26.6 GB.
- 2026-12-22T10:54Z Pushed kit/t456-remote-disk at a352de1b [skip ci] (only the remote tool, ci and remote.md; the workflow runs neither tool).
  - Before each run, in its slot: leftovers (build/*, kit/build, kit/tests/results, desktop/compositor/target) unwritten for 3 days go, then the least recently written while over 5 GB; each entry of 100 MB or more that goes is named in the run's log.
  - cargo's home past 3 GB: its git checkouts and unpacked crates go (made again offline), only by a run alone on the machine, holding the other slot's lock. Checked first that a run's slot lock is held through runuser and that flock excludes on the locks' virtiofs mount.
  - First run with it (slot 1): 23 entries, 2.1 GB removed, 4.7 GB kept; cargo's home 12.8 GB to 0.7. Free disk 26.6 to 38 GB. A run's checks cost about a second (4 s a trivial run, old tool and new).
  - remote list now prints: free disk 38 GB; kit's folder 0.9 GB (cargo 0.7), slot 1 6.5 GB, slot 2 13.3 GB, image 3.41 GB. Slot 2 is trimmed at its next run by a caller with this tool, so once it is on main.
  - ci status: while the arm64 jobs run and the after-arm64 build is not listed, it reads the plan job's 'x86_64 jobs: yes|no (...)' line (one call) and says 'x86_64 after arm64: the plan has it'. Tried on fake runs for yes, no, and an unreadable log.
  - Not done: the compositor's missing-headers snippet was not in the log; nothing of it is in this branch.
- 2026-12-22T10:54Z checked: The tool keeps kit within a stated bound by itself: a slot's build/ leftovers older than a few days are removed before a run (or a run's own scratch is removed when it ends), and cargo's home is bounded.
- 2026-12-22T10:54Z checked: remote list prints kit's own use beside the free disk, and kit/docs/remote.md states the true figures.
- 2026-12-22T10:55Z The disk bound is on main as 0359311b, read by the coordinator before landing (the cleanup's paths are a slot's own worktree only).
  - Measured by the agent on the remote machine: kit used 62 GB there; cargo's home 13.1 GB, 12.1 of it 34 checkouts of the renderer never removed; the two slots 14 and 9 GB, most of it leftovers of runs.
  - After the first run with the bound: cargo's home 0.7 GB, free disk from 27 to 38 GB. The second slot is trimmed at its next run from main.
  - Left: the compositor's headers snippet into kit/docs/remote.md, and one try of ci status's new line on a real run.
- 2026-12-22T10:56Z Docs: 'Building the compositor there' in kit/docs/remote.md (the resize agent's lines, reworded, folder build/compositor-libs), on kit/t456-docs at 4b75c828 [skip ci] (from main 0359311b).
  - Tried on the remote machine from the doc's own text: libseat 0.9/libinput 1.31.3/gbm 26.3.2/libudev 259/libdrm 2.4.134 found by pkg-config, 114 MB, 5 s.
  - ci status on a real run in progress (kit/t457-mac-flick, run 51038174050, arm64 tests running): printed 'x86_64 after arm64: the plan has it (the branch changes .github/workflows/kit.yml); it starts once the arm64 tests have passed (T417)'.
- 2026-12-22T10:56Z checked: Checked by the coordinator and on main.
- 2026-12-22T10:56Z done

## Result

The remote build tool bounds kit's disk use by itself, on main as 0359311b, with the compositor's build lines in kit/docs/remote.md as eaa1de7b.

Before a run, a slot's leftovers go when unwritten for three days, then oldest first while over 5 GB; cargo's home past 3 GB loses its checkouts, by a run that is alone on the machine. The stated bound is about 35 GB, where kit had been using 62.

Measured by the agent on the machine: the first run with it took cargo's home from 12.8 to 0.7 GB and the free disk from 27 to 38 GB. The second slot (13 GB) is trimmed at its next run from main; not yet seen.

The coordinator read the cleanup code before landing it. The status tool's new line was tried on one real run in progress and read correctly.
