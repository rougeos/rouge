---
id: T2003
title: Files — Measure which frame first shows the requested folder on Linux
status: done
owner: Files launch reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:05Z
parent: T1438
---

## Goal

Use Kit’s T1441 frame observations with Files and a generated Home on Linux. Measure the first presented frame and the first one showing the intended entries. Keep any blank or old frames in the record.

Use an isolated hosted session. Keep the existing benchmark unchanged. Distinguish this check from the installed machine’s launch time.

## Done when

- [x] Check a cold start and a second opening with different generated names. Identify presented rows and any gap. State the clock, sample count and missing evidence.
- [x] Review the raw frame evidence and decide what the next installed check needs to record.

## Log

- 2026-12-27T07:56Z started: Check how the presented-frame probe records real Files rows, then compare cold and second openings on a disposable hosted Linux session.
- 2026-12-27T07:58Z The hosted tool requires a trial branch. Using pushed main 0d41d394ca as the base for a standalone script, keeping the existing benchmark unchanged.
- 2026-12-27T08:00Z Signed trial 485902487 on kit/t2003-files-first-rows. The two cases start in a child folder or in Home. Each closes the last window, renames all four Home files, then calls Activate in the same process. The compositor and saved window rows confirm the close.
- 2026-12-27T08:00Z Hosted arm64 trial gh-52078415851 started. The tool found matching native sources in Kit run 52073044335. The command requires the matched module and compositor.
- 2026-12-27T08:02Z Trial gh-52078415851 produced three presented frames with all four intended child rows. The test close needed the headless compositor’s test input setting. Retained the incomplete sample separately and set that flag for the next job.
- 2026-12-27T08:02Z Started gh-52078621216 on the same signed script and native source match, with the compositor setting used by Kit’s headless lifetime checks.
- 2026-12-27T08:04Z Hosted job gh-52078621216 passed. Across eight fresh processes and eight reopens the first confirmed frame contained all four intended Files row keys in order. No earlier empty, hidden or stale listing was recorded.
  - The 64 frame records include 60 confirmed and four without a time, each after the first confirmed presentation. The measured gap was zero frames in every pair. This measures visible row keys under instrumentation, not text pixels or installed performance.
- 2026-12-27T08:04Z Replay from the root with python3 -B build/t2003/read.py. Wall-clock milliseconds start before the process harness or gdbus Activate. First useful times for four CPU pairs spanned 107.6–117.1 cold and 26.3–28.6 reopened. Four GPU-requested pairs spanned 1421.2–1480.7 and 124.5–129.4.
  - CPU reopens had no time on frame 5. One GPU reopen went from frame 5 to 8. All reopens had confirmed correct keys on frame 4.
  - The first trial did not retain the Close reply or distinguish the two close predicates. Missing the test flag normally leaves the window mapped. The same route with the flag confirmed both unmapping and retirement of the saved row.
- 2026-12-27T08:04Z checked: Check a cold start and a second opening with different generated names. Identify presented rows and any gap. State the clock, sample count and missing evidence.
- 2026-12-27T08:05Z I compared the saved records with the hosted output and independently matched the four ordered, visible rows to the requested folder. All 60 presentations had the expected keys. The four records without times came later.
  - For the installed check use a fresh generated Home, record the caller’s launch and activation times on the same clock as presentation, and retain every frame including empty ones. Keep this separate from the launch benchmark. Row keys cannot establish which glyphs were painted.
- 2026-12-27T08:05Z checked: Review the raw frame evidence and decide what the next installed check needs to record.
- 2026-12-27T08:05Z done

## Result

All eight fresh starts and eight reopens on hosted Linux arm64 showed the intended keys in the first confirmed frame. No extra frames were needed to populate the list. The installed benchmark has no row observations and is unchanged.
