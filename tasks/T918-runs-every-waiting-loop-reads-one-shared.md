---
id: T918
title: Runs: every waiting loop reads one shared answer, so that GitHub's budget lasts
status: in-progress
owner: short hosted jobs agent
area: kit
created: 2026-12-23
updated: 2026-12-23T17:11Z
---

## Goal

Every loop that waits for a workflow run asks GitHub for itself. On 2026-12-23 some thirty of them spent the hour's 5,000 calls, and every call failed for everyone for about ten minutes.

One answer is shared instead: the first that needs the state of the runs asks once for the last hundred and writes it to a file under the main checkout's `build/`; the others read that file while it is less than a minute old.

## Done when

- [x] `kit/tests/tools/ci wait`, `remote wait gh-…` and `remote status` read the shared answer, and ask for a run's jobs only when the run's state changed or it ended
- [x] Thirty waiters at once make no more than 60 calls an hour together, measured
- [x] Two that ask at the same moment make one call; a writer that dies leaves no lock behind; a refused call is "not known" and waits for the time GitHub names
- [x] `os/tools/ci-wait` reads the same file, agreed with the OS coordinator
- [x] The rule is in `agents/ci.md`

## Log

- 2026-12-23T16:42Z started
- 2026-12-23T16:51Z Built on kit/t918-shared-runs, head 6eb7a2b9a6, sent for landing: one module, kit/tests/tools/github_runs.py, which kit's ci and remote both use.
  - The last answer about the hundred newest runs is kept in build/github-runs.json of the main checkout and asked for again when it is a minute old, under a lock that ends with its process.
  - A refused call writes until when nobody asks, from the header of the refused call itself. A going run whose last answer is over three minutes old is 'not known'.
  - Checked with a stand-in for GitHub, real file and lock: thirty waits of ten minutes make at most 10 calls, so 60 an hour; two at once make one; a killed writer blocks nobody; after a refusal nobody asks before the named time.
  - 13 checks, and 20 different faults put into the module and the two tools, each caught. Also tried against GitHub: list, status and wait.
  - Found: with today's traffic the hundred newest runs reach back 40 minutes, so a longer run is asked for by itself, one call in two minutes for all who wait on it.
  - Not done here: os/tools/ci-wait is the OS coordinator's, who has the module's use. A worktree has the new tools only after merging main.
- 2026-12-23T16:51Z checked: `kit/tests/tools/ci wait`, `remote wait gh-…` and `remote status` read the shared answer, and ask for a run's jobs only when the run's state changed or it ended
- 2026-12-23T16:51Z checked: Two that ask at the same moment make one call; a writer that dies leaves no lock behind; a refused call is "not known" and waits for the time GitHub names
- 2026-12-23T16:51Z checked: The rule is in `agents/ci.md`
- 2026-12-23T16:54Z The new checks also pass on a Linux runner (gh-51386858673): 13 of the shared answer, 8 of the hosted jobs.
  - Two limits of the shared answer: a wait without --all asks for the run's jobs once in two minutes from its 12th minute on, to end when the arm64 jobs have. And sixty calls an hour holds for runs among the hundred newest; each older run that is waited on adds up to thirty, however many wait on it. So the item on sixty calls stays open for the coordinator to judge.
  - The loose end of T886 is ready as e615822528 on kit/t918-workflow, committed and not pushed: it changes three workflows, so the coordinator reads it first.
- 2026-12-23T16:55Z The shared answer is on main (89ad7d478). What holds of the sixty calls an hour, accepted by the coordinator: it is for waits on runs among the hundred newest, however many wait, measured with a stand-in for GitHub (thirty waits of ten minutes, at most 10 calls). Each older run that is waited on adds at most thirty calls an hour.
  - The workflow change is pushed as a7be00b6e on kit/t918-workflow (the earlier e615822528 on today's main). A full kit run and a hosted job that compiles are started on it; the OS coordinator has the change of kit-job.yml to read.
- 2026-12-23T16:55Z checked: Thirty waiters at once make no more than 60 calls an hour together, measured
- 2026-12-23T16:56Z checked: `os/tools/ci-wait` reads the same file, agreed with the OS coordinator
- 2026-12-23T16:56Z The OS coordinator has read a7be00b6e, all three workflow files: it may land. os/tools/ci-wait reads the shared answer since 8974e1359 on main.
  - Ten agents whose waits still ran on old code have been told how to start them again from the main checkout. Two waits belong to T769, which names no agent.
  - Running: the full kit run 51387660151 and the hosted job gh-51387748267 that compiles.
- 2026-12-23T17:02Z The hosted job gh-51387748267 failed as its command asks when the renderer is compiled again: the download was skipped, as there was no artifact a new branch may take. The builds of the full run 51387660151 skipped it too, so the new download is untried so far.
  - Cause: the renderer's pin moved on main at 16:16Z and kit.yml has not run on main since 08:00Z; only builds of main or of the same branch are taken. The coordinator has been told; one run on main would end it for all branches.
  - Next: the same hosted job again once this branch has its own renderer build, then the macOS job alone.
- 2026-12-23T17:04Z The coordinator started a kit run on main, 51389258622, so that new branches find the renderer again, and allowed a second macOS job. The rule is written in kit/docs/ci.md and in the renderer's README, step 9: a landing that moves the pin is followed at once by a kit run on main.
- 2026-12-23T17:11Z The new download works on Linux (gh-51389969885): 856 MB in 5.2 s over eight connections, no part started again, its SHA-256 checked, unpacked in 5 s.
  - The job is still red: the renderer's main crate was compiled again (117 s) though the artifact was there. A warm kit run compiles only our own crates, so this belongs to the hosted job or to the new pin, and is being looked for with cargo's own reasons (gh-51390916673).
