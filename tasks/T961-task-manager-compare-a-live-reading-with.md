---
id: T961
title: Task Manager — Compare a live reading with the session counters
status: done
owner: Apps measurement agent
area: apps
created: 2026-12-23
updated: 2026-12-29T19:27Z
parent: T506
---

## Goal

Prepare the read-only part of the image check for T853. Use the real Task Manager controller and Kit T788 with a generated session first. Compare what the controller returns with the counters covering the same interval. Include an installed app, a desktop app and the exit of one of them.

Only report counts, differences and timing. Keep app identities and private information out of the report. The OS coordinator controls the image and the signed-in test account.

## Done when

- [x] Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- [x] Give OS a bounded read-only check that works without a window or a new service. Exercise it with generated inputs first and record the comparison method. Identify any needed Kit or image support.
- [x] Review the result with OS. Record the actual image readings when available. Keep installed window and account isolation checks in T853.

## Log

- 2026-12-23T18:17Z started
- 2026-12-23T18:18Z Using the T880 controller and Kit reader at 2dd3040c0 in scratch. The worker timestamps units separately and skips unchanged publications. Public output alone does not identify the interval of the counters. Comparing a clock observation inside the generated replay with ordinary external timestamps. No installed-app helper or real account input.
- 2026-12-23T18:20Z The generated Linux arm64 comparison produced 14 controller publications and 23 rows with the original public source. A separate scratch run observed the worker timestamps. Idle, two busy units, a reset, a restart, missing measurements and three exits matched.
  - Using the actual interval gave zero CPU difference at six decimals and zero memory difference. Waiting through two unchanged readings made a receipt-based calculation differ by about 0.67 core. Replaying at the normal one-second pause.
- 2026-12-23T18:22Z At a one-second pause the unmodified reader delivered 14 publications and 23 rows in 15.2 s. Idle, busy, three missing measurements, one restart, one reset and three exits had no row count, missing state or memory difference. A separate generated clock observation found zero difference at six decimals for 17 CPU comparisons.
  - The unmodified source had a 0.358 core difference after a 257 ms external delay. Across two unchanged polls the notification gap reached 3032 ms and a receipt-based comparison differed by 0.663 core. Treat intervals that cannot be reconstructed as inconclusive.
  - The standalone generated replay with the unchanged reader passed 103 checks. Reproduce with bash build/t961/run portable public. The first portable renderer kept a test channel alive. The revised runner drains its scheduler and exits. No installed session or OS handoff. The method is in build/t961/README.md.
- 2026-12-23T18:22Z checked: Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- 2026-12-23T18:22Z blocked: Waiting for Apps review before OS handoff. Exact image intervals need evidence of Kit sample boundaries. OS owns the installed session in T853.
- 2026-12-23T18:25Z Reviewed the controller comparison and Kit’s clock. Each unit is timed at the read. A notification can skip unchanged polls. Memory counts anonymous, kernel and shared memory.
  - Asked OS and Kit how to bound a steady workload on the T853 image. Keep ambiguous intervals inconclusive. The 103 portable checks use generated inputs only.
- 2026-12-23T18:25Z blocked: Waiting for Kit and OS on the interval check and controlled T853 workloads. The generated check cannot verify a signed-in image.
- 2026-12-23T18:43Z Kit confirmed the memory fields and proposed a second clock during T853. Asked OS to capture usage_usec for the two units every 100 ms with a monotonic timestamp. Bound the possible CPU rates by readings on either side of each endpoint, accounting for multiple cores and restarted units.
- 2026-12-23T18:45Z unblocked
- 2026-12-23T18:45Z Preparing an independent monotonic reference for two generated app units and a bounded comparison before the OS handoff.
- 2026-12-23T18:46Z The image already carries Node for the system apps. Using only its built-in readers and monotonic clock. Each CPU read is bracketed separately. A comparison needs independent bounds for both Kit endpoints. A receipt time alone cannot supply them. Memory observations can show nearby differences but cannot bound a changing gauge.
- 2026-12-23T18:47Z The first bounded run sampled two generated units 28 times apiece at a nominal 100 ms. The synthetic observation of 2.3209 cores fit the 2.0888 to 2.5531 range. Adding two cores exceeded it by 1.7678. The memory comparison caught an extra 8192 bytes. Eleven missing, reset, stale or unalignable cases were inconclusive.
- 2026-12-23T18:48Z Three bounded Linux arm64 runs each sampled 28 pairs. Largest delay 11.147 ms, longest single-unit read span 378 microseconds. Both known differences were detected each time. Truncated input and excessive duration were refused without exposing any text.
  - The two standalone scripts and clock guidance are ready for Apps review. Each bracket must enclose the Kit timestamp and counter read. Process-relative timestamps need independent conversion to the reference clock. No installed agreement follows from public notification times.
- 2026-12-23T18:48Z blocked: Awaiting Apps review before OS handoff. Image measurements and interval evidence remain with T853.
- 2026-12-23T18:50Z Reviewed the standalone sampler, bounds and three generated traces. Sent the reference and comparison to OS for T853. CPU units must be aligned to the reference clock and include both the sample time and counter read. Neighboring memory readings cannot establish the exact value between samples.
- 2026-12-23T18:50Z blocked: OS has the comparison. Waiting for T853 and independent timing of the controlled workloads on the installed image.
- 2026-12-23T18:50Z checked: Give OS a bounded read-only check that works without a window or a new service. Exercise it with generated inputs first and record the comparison method. Identify any needed Kit or image support.
- 2026-12-23T23:31Z OS confirmed the reviewed sampler for T853. Keep the paired counter traces private and report only timing and differences. The installed check still needs independent evidence for both sample boundaries.
- 2026-12-24T05:32Z I repeated the T1249 trial. Two worker messages can conceal an unchanged poll. With a burst, the correct 0.199 core would have been compared against 1.086 to 1.192 cores. A delayed callback understated use by 0.414 core.
  - For T853 use a fresh subscription and a known new app to bound the second reading. Require independent evidence of consecutive polls. If the service does not have that evidence, report CPU as inconclusive. The trial’s minimum pause of 0.9 s is an assumption.
- 2026-12-24T07:27Z OS ran the icon probe on the test PC with the image library at desktop b6fe0bf4. The 16 by 16 image stayed associated through sorting and no row remained after exit. This checks the icon path. The resource comparison still needs T853.
- 2026-12-24T12:46Z T1449 verified consecutive poll boundaries on arm64 using a private reader with the installed sources. One silent active poll mattered. All seven eligible CPU rates fit the measured ranges. The broadest was 0.0565 core wide. All eight memory readings matched their surrounding gauges.
- 2026-12-26T23:29Z T1840 showed why the sign-in peak needs an independent measurement. Ten generated apps with different peaks delivered identical readings. Adding staggered maxima also overstated the simultaneous peak. OS will use the account’s memory.peak for that interval. The installed Task Manager comparison remains separate.
- 2026-12-29T19:24Z unblocked: T853 finished. Reviewing the recorded readings and which CPU intervals can be compared directly.
- 2026-12-29T19:27Z Reviewed OS T853 and independently matched 41 displayed rows to the session counters on the installed x86_64 image 28. Across three observations of two steady loads, the largest CPU difference was 0.2 percentage point of a core. The idle load read zero. All nine memory differences were zero to the displayed precision.
  - Both busy rows were gone after their units stopped. Four readings from installed packages differed by at most 0.1 MB. A changing built-in row differed by up to 3.4 percentage points for CPU and a built-in memory reading by up to 2.9 MB.
  - The system sampled CPU for six seconds, then read the screen. These intervals do not identify the two endpoints of Kit’s shorter poll. Exact agreement for that interval remains inconclusive. T1449 separately measured consecutive polls.
- 2026-12-29T19:27Z checked: Review the result with OS. Record the actual image readings when available. Keep installed window and account isolation checks in T853.
- 2026-12-29T19:27Z done

## Result

Compared 41 rows with the image 28 counters and verified that both busy rows disappeared after exit. The six loaded comparisons differed by at most 0.2 percentage point. The installed trial cannot establish an exact CPU comparison between different sampling intervals.
