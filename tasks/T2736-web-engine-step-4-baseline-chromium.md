---
id: T2736
title: Web engine Step 4: baseline Chromium Stable Linux builds (x86_64 + arm64) on 32-core GitHub runner
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2027-01-01T00:05Z
parent: T1656
priority: high
---

## Goal

Owner green-lit Step 4 of kit/docs/proposals/web-view-engine.md (2026-12-29): start from-source Chromium builds for Linux only (x86_64 and cross-compiled arm64) on a GitHub 32-core Linux x64 larger runner (128 GB RAM, 1 TB SSD, Stable channel). Never build Chromium on the owner's Mac.

Prepare Step 4 cleanly on a work branch (workflow_dispatch only, triggered manually on trusted branches only, never on fork PRs):
- Pin the current Chromium Stable source release + depot_tools/toolchain inputs.
- Build stock Chromium for Linux x86_64 and cross-compiled Linux arm64 on the 32-core runner (runner label TBD from owner).
- Measure: (1) full build time & per-minute cost for x86_64 and arm64, (2) bit-for-bit reproducibility across two builds, and (3) incremental rebuild/relink time after a 1-line C++ change.
- Keep everything ready to run the moment the owner confirms the 32-core GitHub runner label; do NOT trigger paid larger-runner jobs until the label is confirmed and cost guardrails (timeout-minutes, concurrency=1/2) are set.

## Choice

Can you make the machine rouge-large-x64 available to our repository?
Our first job for it waited 20 minutes and was given no machine, so it was stopped. Nothing was built and nothing was billed.
The likely reason: GitHub does not lend such machines to public repositories until that is switched on. We cannot see these settings.
In the organization's settings, Actions, Runners: is it shown as Ready, with at least one machine at a time?
In Actions, Runner groups, the machine's group: give it the repository rougeos/rouge, allow public repositories, and allow only the workflow rougeos/rouge/.github/workflows/chromium.yml@refs/heads/kit/t2736-chromium-build.

1. Done, try again
2. It looks right already

## Answer

- 2027-01-01T00:01Z option 1: Done, try again; Owner (2026-12-31): "I was missing public repos. Try again."

## Done when

- [ ] Manual workflow_dispatch Chromium Step 4 build workflow and scripts are ready and reviewed (strictly never runs on the owner's Mac or untrusted fork PRs)
- [ ] Stock Chromium Stable builds cleanly for Linux x86_64 and cross-compiled Linux arm64 on the 32-core GitHub runner
- [ ] Measured and logged: build time, dollar cost, bit-for-bit reproducibility across two builds, and 1-line patch incremental rebuild time

## Log

- 2026-12-30T06:24Z started
- 2026-12-30T06:39Z Branch kit/t2736-chromium-build at 68afeafe: tools/chromium (pins, one script per stage) and the hand-started workflow. The release's full archive holds every input but the arm64 sysroot (checked on a free runner, run 52694718198).
  - Now trying on free runners, run 52696377040: the guards, gn gen for both targets, a small official target (d8) built twice with no network and compared.
  - No paid run has been started.
- 2026-12-30T07:05Z Free runner trials: guards refuse as written (run 52698880999, job guards). gn gen with every source present now passes for x64 and arm64.
  - Two faults were found and fixed before any paid run: the release archive leaves clang's version stamp empty, and one pinned-input check read the wrong file. d8 is compiling for both targets.
- 2026-12-30T09:11Z Takes over (the earlier agent was cut off). Found: branch at a85abd020a, free trial run 52698880999 ended green; reading it, then the estimate.
- 2026-12-30T09:12Z Run 52698880999 green: d8 (V8 shell) built for x64 and arm64 with no network, x64 twice with the same bits; 43.5 min x64, 92 min arm64 on the free 4-processor runner. Now timing a random sample of 600 compile steps of the whole browser on free runners (both targets), to base the estimate on the browser and not on V8.
- 2026-12-30T10:03Z Estimate written in tools/chromium/README.md (branch kit/t2736-chromium-build), from run 52718770401 (600 random compile steps per target, free runners).
  - 32 processors, build from nothing: x86_64 about 1.6 h and $8, arm64 about 2.3 h and $12. Linking is the weakest figure.
  - The whole of step 4 about $44 ($36 to $62). Not built or linked: the whole browser. No paid run started. Waits for the runner label.
- 2026-12-30T10:03Z The estimate is with the lead coordinator: about $8 for one x86_64 build and $12 for arm64 on 32 processors; about $44 for the first full trial. No paid run before the lead agrees and a spending limit is set.
- 2026-12-30T10:04Z The lead coordinator, 2026-12-30: no paid run until the page protection (T2732) has its verdict, and the owner has given the runner's label and a spending limit. The branch is parked at 17bf7d1d80.
- 2026-12-31T22:22Z Owner, 2026-12-31: created GitHub-hosted 64-core Linux x64 larger runner "rouge-large-x64" ($0.162/min) with a < $500/mo budget. Cleared by lead-coordinator to start Step 4 paid runs on kit/t2736-chromium-build (~$48–$65 expected for Step 4; keep $30/job guard and manual workflow_dispatch-only guards enforced).
- 2026-12-31T22:24Z started
- 2026-12-31T22:24Z t2736-chromium-build runs step 4: free check first, then one paid run at a time on rouge-large-x64, stopping if the billed sum nears $65 or a paid run fails.
- 2026-12-31T22:24Z Free check started on 5e882adfe1: run 53048087244. No paid run yet, $0 billed.
- 2026-12-31T22:33Z Check run 53048087244 green ($0). Paid run 1 of x86_64 (build-and-rebuild, rouge-large-x64) started: run 53049074881. Billed so far $0.
- 2026-12-31T22:55Z Paid run 53049074881 (build-and-rebuild x64) cancelled at 22:53Z: still queued after 20 minutes, no runner assigned, no step ran. Billed $0; sum so far $0.
  - Likely cause, not verified (needs organization admin): the runner group of rouge-large-x64 does not offer the runner to this repository.
  - Nothing more started. Needs the owner or an org admin to check the runner's group and status, then the same run can be started.
- 2026-12-31T22:55Z blocked: The paid runner rouge-large-x64 took no job in 20 minutes. An org admin needs to check that it is ready and that its runner group serves this repository.
- 2026-12-31T22:55Z assigned: kit-coordinator
- 2026-12-31T22:55Z asked: Can you make the machine rouge-large-x64 available to our repository? Our first job for it waited 20 minutes and was given no machine, so it was stopped. Nothing was built and nothing was billed. The likely reason: GitHub does not lend such machines to public repositories until that is switched on. We cannot see these settings. In the organization's settings, Actions, Runners: is it shown as Ready, with at least one machine at a time? In Actions, Runner groups, the machine's group: give it the repository rougeos/rouge, allow public repositories, and allow only the workflow rougeos/rouge/.github/workflows/chromium.yml@refs/heads/kit/t2736-chromium-build. (1: Done, try again; 2: It looks right already)
- 2026-12-31T22:55Z priority: high
- 2027-01-01T00:01Z answered: option 1 (Done, try again); Owner (2026-12-31): "I was missing public repos. Try again."
- 2027-01-01T00:01Z Paid run x64 build-and-rebuild started again at 00:01Z (2027-01-01): run 53059132943 on 5e882adfe1. Billed before it: $0.
- 2027-01-01T00:05Z Run 53059132943: paid job got a runner at 00:01:41Z (rouge-large-x64, group rougeos-chromium); the machine step passed, so at least 200 GB is free.
  - Processors and memory not read yet: GitHub serves no job log while a job runs. They are read when the job ends.
