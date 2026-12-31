---
id: T1389
title: Weekly organization review of the OS part: week of 2026-12-24
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T10:39Z
blocked: Five of the nine stages are on main. T1503 goes out with the clean-up after the sixteenth joint branch; T1499 and T1501 are queued and hold nothing up. The next weekly review is due by 2026-12-31.
---

## Goal

The OS part of the repository is read whole, and what is out of place is said, with a plan in small stages (the owner's weekly rule, agents/coordinators.md).

It covers os/, lab/ and the OS pages in specs/ and agents/. Apps, the desktop and hardware/apple have their own reviews.

## Done when

- [x] A ranked list of what is out of place, each with its evidence: code in the wrong folder, a thing done twice, files grown too large, names that disagree, a page that no longer matches the code
- [x] A plan in small stages, each of which changes no behaviour and says how that is proven
- [ ] The stages worth doing are carried out one at a time, between other landings

## Log

- 2026-12-24T10:26Z started
- 2026-12-24T10:26Z Review started: reading os/, lab/, the OS workflows and pages at origin/main 07181b5b8 (read only).
- 2026-12-24T10:29Z Measured collisions over the merges since 2026-12-10: the per-branch line in base.yml's push trigger is the largest single source of merge conflicts; next integrity.py (mostly one test function), integrity_groups.py, accounts.py. Read-only; no builds.
- 2026-12-24T10:29Z Pages checked against the code: os/README.md (no row for services or peer; accounts job table and unit-test count stale), os/docs/ci.md accounts table, os/docs/service.md test instructions, spec 08 section 2. Writing the report.
- 2026-12-24T10:30Z Report written (build/t1389/report.md): ranked list with evidence and ten stages. The first two: the push trigger of the OS workflows (needs the coordinator's decision, it changes which pushes run) and the stale page rows. Nothing tracked changed by the review; the stages are not started.
- 2026-12-24T10:32Z Coordinator's go-ahead: S1, S2, S6 and S3 as separate commits on base/os-tidy. Started.
- 2026-12-24T10:32Z The review is read: a ranked list of nine points, each counted, and ten stages.
  - Taken now: a branch no longer edits the workflow's trigger (29 merges since the 10th conflicted in that line); the pages that send a newcomer astray; four tools and a workflow that nobody calls go; one test a line in the list of test groups.
  - Placed after the branches in flight: one table for the accounts parts, the image checks out of the workflow into a script, the long test files split.
  - The older account front end over systemd-homed goes too, as a stage of its own after T1305 and T803: the owner decided its replacement as a whole (D134), and the condition is met.
- 2026-12-24T10:32Z checked: A ranked list of what is out of place, each with its evidence: code in the wrong folder, a thing done twice, files grown too large, names that disagree, a page that no longer matches the code
- 2026-12-24T10:32Z checked: A plan in small stages, each of which changes no behaviour and says how that is proven
- 2026-12-24T18:10Z base/os-tidy pushed at 0dfce38e8 (main merged first): S1, S2, S6 and S3 as separate commits, signed. Local checks passed: ci-plan self-test, test_harness (62), own-elements check, workflow YAML, links, and the integrity plan identical before and after S3. Waiting for the run the push starts.
- 2026-12-24T19:47Z Proof so far: the push started base by itself (run 51641054134) on a branch named in no workflow; its plan job passed. accounts-root also started, because the branch changes its own workflow file, which is in its paths; cancelled. The lint job waits for a cold image build (main's run is building the same).
- 2026-12-24T20:26Z Run 51641054134 passed (136 min, the image build was cold): plan and lint (x86_64) green on base/os-tidy at 0dfce38e8, every test job skipped by the word. base/os-tidy is ready for the coordinator. Tasks for the remaining stages are written in build/t1389/tasks.md.
- 2026-12-24T20:27Z On main: the first three stages, and the repair of the account service's root tests. The other six are tasks T1498 to T1503, each with what proves that it changes no behaviour, placed in the plan. Main's next run runs everything on it.
- 2026-12-24T22:07Z assigned: os-coordinator
- 2026-12-24T22:07Z blocked: No agent is on it. Three stages are on main; the other six are tasks of their own (T1498 to T1503), and each starts between other landings.
- 2026-12-28T11:36Z blocked: Five of the nine stages are on main. T1503 goes out with the clean-up after the sixteenth joint branch; T1499 and T1501 are queued and hold nothing up. The next weekly review is due by 2026-12-31.
- 2026-12-29T03:17Z This week's review begins: os/, lab/ and the OS pages at origin/main, read only.
- 2026-12-29T03:26Z Second review written: nine points, each counted. First proposed: shorten specs/os-plan.md, and one element a line in own-elements. T1499 and T1501 are still worth doing. Nothing tracked was changed by the review.
- 2026-12-29T03:27Z This week's review is done (2026-12-29): nine points.
  - Now: the plan page is short again; the image checks move out of base.yml (T1499), since no open branch changes that file.
  - With the twenty-fourth: os/tools/own-elements has one element a line. It had 15 conflicts in five days.
  - After it: the services' shared questions, the updater's tests, and T1501.
  - No dead test, tool, element or workflow input was found.
- 2026-12-29T10:38Z A further reading of the OS part: where the earlier points stand, and new ones (the rules file is near its size limit, tests that no run starts, the updates test's parts written many times). Nothing tracked changed by the reading.
- 2026-12-29T10:38Z Eight follow-up tasks are proposed to the coordinator; none is created or started.
- 2026-12-29T10:39Z The review of this week is read and its findings are placed: five new tasks (the updates test's table, the tests that nothing ran, room in AGENTS.md, the storage code's tests, one way to wait). Moving the installation tests out of updates.py comes after the table. Two small duplicates go to T2528.
