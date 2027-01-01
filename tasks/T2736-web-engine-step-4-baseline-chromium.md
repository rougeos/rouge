---
id: T2736
title: Web engine Step 4: baseline Chromium Stable Linux builds (x86_64 + arm64) on 32-core GitHub runner
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2027-01-01T05:56Z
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

- [x] Manual workflow_dispatch Chromium Step 4 build workflow and scripts are ready and reviewed (strictly never runs on the owner's Mac or untrusted fork PRs)
- [x] Stock Chromium Stable builds cleanly for Linux x86_64 and cross-compiled Linux arm64 on the 32-core GitHub runner
- [x] Measured and logged: build time, dollar cost, bit-for-bit reproducibility across two builds, and 1-line patch incremental rebuild time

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
- 2027-01-01T00:38Z Run 53059132943 (x64 build-and-rebuild) FAILED, 00:01:41Z to 00:37:22Z: 36 billed minutes, $5.83. Billed sum of step 4: $5.83. Nothing more started.
  - Machine as the guard counts: 64 processors, 251 GB memory, 1.9 TB free.
  - Fetch, unpack and configure 2 minutes; build stopped after 33.3 minutes at step 47,513 of 57,873; peak memory 54.5 GB, disk in use 98 GB.
  - Cause: a program the build makes and then runs (v8_context_snapshot_generator) finds no libglib-2.0.so.0: the pinned build machine lacks libraries that such programs load.
  - Repair proposed, waiting for the coordinator.
- 2027-01-01T00:38Z Coordinator: go for the free repair; no paid run until it says so. Billed sum stays $5.83. Starting: package list from the release's own install-build-deps.py, then a free library check for both targets.
- 2027-01-01T00:38Z The coordinator read the failed run's log: the cause is confirmed, a program of the build needs libglib-2.0.so.0 and the build machine has no such package. Billed $5.83 in all.
  - Go for the free repair: the packages from Chromium's own list, and a free test of every program that the build runs. No paid run starts before it is green and the go is given.
- 2027-01-01T00:39Z The lead coordinator gives the go for the paid runs, 2027-01-01 00:39Z: once the free repair and its test are green, x86_64 starts again. Another failed paid run stops the work and goes to the lead.
  - The lead allows a stop at $80. The coordinator keeps $65, which the owner set, as long as the sum stays near $57.
- 2027-01-01T00:40Z Free library check committed (4410e5d4f6, still the old package list); check run 53063720249 started, expected red on libglib. Billed sum $5.83.
- 2027-01-01T00:49Z Red as intended, run 53063720249 (old list): the check names libglib-2.0.so.0 and the other missing libraries (x64; it stops before arm64).
  - But it did not look at v8_context_snapshot_generator, torque or mksnapshot: a gap in the check, being found.
  - Run 53064743933 started on 1df609f4af: the release's library list added, a printout for the gap, and one glib program built and started. Billed sum $5.83.
- 2027-01-01T01:06Z Run 53064743933 green but partly hollow: ninja's inputs list omits programs an action only waits for, v8_context_snapshot_generator among them. Also it built and started one glib program (character_data_generator, 8.5 min, ended 0); the package list held for both targets.
  - Fixed: the check now walks the ninja graph from the goals and fails if it does not reach the generator. Pushed 95c46aa958, check run 53066691602 started. Billed sum $5.83.
- 2027-01-01T01:18Z Free repair done, head 6040e31791 (same files as 95c46aa958). No paid run started; billed sum of step 4 stays $5.83.
  - Green: run 53066691602, both targets (47 and 43 programs, every library loads, package lists hold, one glib program built and started).
  - Red with the old list: run 53066716169, names libglib-2.0.so.0 and shows v8_context_snapshot_generator among the programs that would fail.
  - Rough sum expected: about $51 for the four runs still to do, $57 with the failed one. Waiting for the coordinator's word before any paid run.
- 2027-01-01T01:19Z Coordinator accepted the repair; the lead coordinator gave the go for the paid runs. First one more free step: missing sources now found by the same graph walk, and tools called by a bare name looked for. Check run starting; if green, the paid x64 run follows. Billed sum $5.83.
- 2027-01-01T01:41Z Free check 53068280856 green for both targets on bedb65d047 (no source missing; bare-name tools cp, ln, mv, rm; every library loads). Paid x64 build-and-rebuild started: run 53070578835. Billed before it: $5.83.
- 2027-01-01T02:49Z Paid x64 build-and-rebuild PASSED, run 53070578835, 01:40:24Z to 02:47:03Z: 67 billed minutes, $10.85. Billed sum of step 4: $16.68.
  - Build from nothing 48.5 min, peak memory 57.6 GB, disk in use 102 GB; chrome link 296 s (its own peak memory not measured).
  - Package 4,867 files, 777 MB unpacked, 209 MB compressed, kept 3 days.
  - Rebuild after one line: .cc 3.5 min ($0.57), web_contents.h 11.2 min ($1.82), both passed.
  - arm64 not started: waiting for the coordinator's word. Figures in tools/chromium/README.md on the branch.
- 2027-01-01T02:53Z Coordinator: the x64 build is read and accepted (67 minutes, 10.85 dollars; 16.68 in all). Go given for the arm64 build alone.
- 2027-01-01T02:54Z Coordinator's go for arm64: paid build-and-rebuild started on c4bd3d0e21, run 53078572047. Billed before it: $16.68; cancelled if it would pass about $22.
  - The x64 package (run 53070578835) is kept until about 02:30Z on 4 January 2027: the second x64 build and its comparison come before then.
  - The link's own peak memory is left out of this run: measuring it needs a change to the workflow, and the run is on the commit as it is.
- 2027-01-01T03:58Z Paid arm64 build-and-rebuild PASSED, run 53078572047, 02:53:21Z to 03:57:20Z: 64 billed minutes, $10.37. Billed sum of step 4: $27.05.
  - Build from nothing 51.8 min, peak memory 55.7 GB, disk in use 109 GB; chrome link 164 s.
  - Package 4,867 files, 757 MB unpacked, 212 MB compressed; kept until about 03:48Z on 4 January 2027 (the x64 one until about 02:30Z).
  - Rebuild after one line: .cc 1.9 min ($0.30), web_contents.h 7.2 min ($1.17), both passed.
  - The two second builds are not started: waiting for the coordinator's word.
- 2027-01-01T03:59Z Coordinator: the arm64 build is read and accepted (64 minutes, 10.37 dollars; 27.05 in all). Go given for the second x64 build and its comparison. The second arm64 build waits for that comparison.
- 2027-01-01T04:00Z Coordinator's go: x64 second build alone, run 53085448354 on e21fb222b6 (differs from the first package's commit bedb65d047 in README.md only). Billed before it: $27.05; cancelled past about $13. Then the free comparison.
- 2027-01-01T04:52Z x64 second build passed, run 53085448354, 03:59:23Z to 04:50:57Z: 52 billed minutes, $8.42. Billed sum of step 4: $35.47. Starting the free comparison with run 53070578835.
- 2027-01-01T04:54Z x86_64: two builds from nothing are the same bit for bit: all 4,867 files of runs 53070578835 and 53085448354 (free comparison, run 53090930220). Same kind of runner, folder and pinned inputs.
  - Billed sum of step 4: $35.47. arm64 second build not started: waiting for the coordinator's word; its first package is kept until about 03:48Z on 4 January 2027.
- 2027-01-01T04:54Z Coordinator: the second x64 build is read and accepted (52 minutes, 8.42 dollars; 35.47 in all). All 4,867 files are the same, bit for bit (comparison 53090930220). Go given for the second arm64 build alone, about 9 dollars.
- 2027-01-01T04:56Z Coordinator's go: arm64 second build alone, run 53091175155 on 0c5a53dd87, which differs from the first arm64 build's commit c4bd3d0e21 in tools/chromium/README.md only (checked). Billed before it: $35.47; cancelled past about $13.
- 2027-01-01T05:00Z The two x64 archives differ by 635 bytes because of times only: same 5,202 entries, order, owners, modes and sizes (compare run 53091297606). Packed again with fixed order, times and owners they have one SHA-256 (run 53091472416). The packing step changes after the paid run ends.
- 2027-01-01T05:44Z arm64 second build passed, run 53091175155, 04:55:23Z to 05:44:12Z: 49 billed minutes, $7.94. Billed sum of step 4: $43.41. Starting the free comparison with run 53078572047.
- 2027-01-01T05:47Z checked: Manual workflow_dispatch Chromium Step 4 build workflow and scripts are ready and reviewed (strictly never runs on the owner's Mac or untrusted fork PRs)
- 2027-01-01T05:47Z checked: Stock Chromium Stable builds cleanly for Linux x86_64 and cross-compiled Linux arm64 on the 32-core GitHub runner
- 2027-01-01T05:47Z checked: Measured and logged: build time, dollar cost, bit-for-bit reproducibility across two builds, and 1-line patch incremental rebuild time
- 2027-01-01T05:49Z arm64: two builds from nothing are the same bit for bit: all 4,867 files of runs 53078572047 and 53091175155 (comparison run 53096224368). Step 4's three Done-when items are ticked.
  - Billed sum of step 4, final: $43.41 (five paid runs, one failed).
  - Head 0415d5d373: the packing step now gives the same archive for the same files (shown by repacking; no paid build has run with it). Free compare with it: run 53096488061 green.
  - Not done: the built browser was never started; the branch is not on main. No paid run is left; waiting for the coordinator.
- 2027-01-01T05:50Z Coordinator: last free piece, starting the built browser from the kept packages (x64 and arm64 on free runners). No paid run. Billed sum stays $43.41.
- 2027-01-01T05:55Z The built browser starts on free runners: x86_64 (run 53096812683) and arm64 (run 53096814985), both Chromium 159.0.8154.112, no library missing.
  - Page with text, picture, script and a VP9 video drawn headless and on a virtual display in software; pictures looked at. Plays VP8, VP9, AV1, MP3, Opus, Vorbis, FLAC, WAV; not H.264, HEVC, AAC, Theora.
  - Own sandbox on (no --no-sandbox); it needed the runner's Ubuntu bar on unprivileged user namespaces lifted. Renderers ran under seccomp in separate namespaces.
  - No paid run. Billed sum stays $43.41. Figures and notes in tools/chromium/README.md on the branch.
- 2027-01-01T05:56Z done

## Result

Stock Chromium 159.0.8154.112 builds from its pinned sources for x86_64 and, cross-compiled, for arm64, in about 50 minutes each on the paid runner.

- Two builds of each target are the same bit for bit: 4,867 files.
- One changed line: 2 to 4 minutes for a source file, 7 to 11 for a header that much includes, in the same job. A later job starts from nothing.
- Five paid runs, $43.41 in all, one of them failed ($5.83).
- The built browser starts on free runners of both processors, with its own sandbox on, and draws a page with a picture, a script and a VP9 video.
- Not tried: a real graphics card, Wayland, sound, our own system. It has no H.264 or AAC, which is an open question of the owner's.

On main as 9a4c77e96b.
