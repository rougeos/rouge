---
id: T152
title: CI: branch runs without the x86_64 jobs, so that runs stop queueing on the job limit
status: queued
owner: ci agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:26Z
---

## Goal

Bottleneck, measured by the kit coordinator on 2026-12-18 at 06:27 UTC: eight kit workflow runs were in flight at once (three running, five queued, main's among them) beside two OS runs, about 130 jobs against the organization's limit of 60 at a time; the drag branch's run had its builds done at 12 minutes and then every test job queued for 15 minutes and more. A kit run is 16 jobs for about 15 minutes, so the limit carries about three runs at a time, and with eight agents pushing, a change waits 30 to 45 minutes for a verdict that takes 15. Seven of a run's 16 jobs are the x86_64 ones, which report without deciding the run (D79).

## Done when

- [ ] Branch runs (kit/<name>) run arm64 and macOS only by default: 9 jobs instead of 16; x86_64 runs on main, on a branch when asked (a workflow input, and a word in the commit message or a path rule for changes that are architecture-specific, such as the native module's build files), and its result on main is read by the coordinator as now
- [ ] ci status, wait and pictures and the task tool understand a run without x86_64 jobs; kit/docs/ci.md and the AGENTS.md pointer say what runs where and why, with the measurement
- [ ] Looked at and stated: what else would cut job-minutes per run without losing a check (jobs that could share a runner, the build artifact's hand-off, the shard count against queueing), as a short ranked list with numbers from recent runs; nothing of it done without the coordinator's word
- [ ] The OS coordinator told before the workflow change is pushed; the workflow run read by the coordinator; landed on main
