---
id: T918
title: Runs: every waiting loop reads one shared answer, so that GitHub's budget lasts
status: done
owner: short hosted jobs agent
area: kit
created: 2026-12-23
updated: 2026-12-24T02:26Z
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
- 2026-12-23T17:21Z Found why hosted jobs compile the renderer's main crate again, in cargo's words (gh-51392344971): 'rune-preview: the env variable CI changed'. A kit run sets CI, the hosted job did not, and the renderer's build script watches it. It is a gap of T886 and not of the new download: the job reported there as compiling with the renderer build (51371213762) had been a cold one.
  - Fixed in ad70b1d95 on kit/t918-workflow: the job's command gets CI=true. Its trial is gh-51393207112.
- 2026-12-23T17:26Z The fix holds (gh-51393207112): with the renderer fetched, a hosted job compiles only our own crates, 102 s with the checks' hooks and 102 s without. Without a renderer build to take it was 267 s. kit/docs/remote.md gave 183 s, a cold build taken for a warm one, and is corrected.
  - The OS coordinator has the new line of kit-job.yml to read. Still to come: the end of the full run 51387660151, then its macOS job alone for the download on a Mac.
- 2026-12-23T17:57Z The full run 51387660151 passed: every arm64 job and macOS. Its x86_64 build took the renderer with the new download in 4 s.
  - One x86_64 job is red, unit-pictures: four checks of the system helper's app names (T613). The same four fail on main in run 51389258622, so they are not from this branch; the coordinator has been told, with a lead.
  - The run's macOS job is started again alone, for the download on a Mac.
- 2026-12-23T18:07Z The download works on a Mac as well (the run's macOS job alone, second attempt, passed): 757 MB in 15 s, no part started again, and the renderer was carried and not compiled.
  - Head to land: 75002ff22 on kit/t918-workflow, which merges cleanly into main. It waits for one thing, the OS coordinator's reading of ad70b1d95 (CI=true in kit-job.yml); the message is sent and not yet delivered.
  - Not tried: kit-mac-module.yml, which runs on main only.
- 2026-12-23T19:24Z The coordinator takes 20d4f375b (what the OS coordinator has read, and the rule about the pin) into the joint tree D, whose run proves the download steps once more. ad70b1d95 (CI=true for hosted jobs) and its line in kit/docs/remote.md wait for the OS coordinator's word on their own; they save a hosted job that compiles 15 to 30 s.
- 2026-12-23T19:38Z Tree D (run 51420238207) says nothing about the download: it moves the renderer's pin, no build of the new one was kept, and its builds skipped the step. The proof is run 51387660151: x86_64 4 s, macOS 15 s.
- 2026-12-23T20:09Z The renderer's fetch over eight connections, the limits of the shards' logs and the compositor's protocols as a trigger are on main in a94530fdf. Left: one line of kit-job.yml, read by the base system's coordinator.
- 2026-12-23T21:49Z No change here: ad70b1d95 and 75002ff22 (kit/t918-workflow) still wait for the OS coordinator, who has not read since about 18:50Z (#7483).
- 2026-12-23T21:49Z Correction to the entry before: when the OS coordinator last read is not known to the minute; the message tool said "3h ago" at 21:17Z.
- 2026-12-23T22:21Z The OS coordinator is asked again in one message, which replaces #7483: ad70b1d95.
- 2026-12-23T23:28Z The OS coordinator has read the workflow files and said yes. Joined on today's main as kit/ci-three, e7891e37b, for the kit coordinator to land.
- 2026-12-24T02:26Z done

## Result

On main in 262c41f82.
