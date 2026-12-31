---
id: T2275
title: Software — Explain an update when only the web engine changes
status: done
owner: apps-software-engine
area: apps
created: 2026-12-28
updated: 2026-12-28T01:51Z
parent: T508
---

## Goal

Review the two proposed meanings in T1662 against Software, Settings and the browser. Identify any screen or data filter that would hide an update or promise a new app version when the shared engine alone changes. Keep the owner’s update policy open.

## Done when

- [x] Follow update and restart from the service to current and proposed screens. Check the same app version, an open browser and a second app using the engine.
- [x] Report any conflict to the OS coordinator before implementation. Separate words, shared download counts and restart policy.

## Log

- 2026-12-28T01:48Z started
- 2026-12-28T01:48Z Flagged one phrase in the T508 preview to OS. The product page promises a new version. Reopening to use the update also covers a shared engine repair.
  - The current action reads the update flag at the same commit. Asked OS for fresh inventory and open marks as the running builds change.
- 2026-12-28T01:49Z Software reads the update flag directly without comparing the app version. The preview’s app page says to reopen to use the new version. That sentence would be misleading if only a shared component changed.
  - I am tracing the shared job, the app list and the restart advice after the download.
- 2026-12-28T01:49Z OS accepted the need to refresh List and Watch for an engine-only repair, for the last old instance closing or reopening and for a second app sharing the engine. These are planned tests. The existing idle and Update Now policy in D540 stays.
- 2026-12-28T01:50Z Found a refresh gap. A delayed shared update can finish without a new group or any app-specific job. Updates currently filters that row out. An open app detail page can refresh when the mark of what is running changes.
  - Counting the two affected apps as two downloads would double-count a single shared repair. The Settings proposal also mentions a new version.
- 2026-12-28T01:51Z The broader flags fit eligible app updates at the same version. Current restart advice depends on a fresh account reading. Only apps still running an older component need to quit and reopen. An earlier job result alone cannot say which.
  - The private source trace covers a shared update affecting two apps, both opening orders, the Settings preference and the sample browser. No product or design changes. The Apps coordinator has the findings for OS.
- 2026-12-28T01:51Z checked: Follow update and restart from the service to current and proposed screens. Check the same app version, an open browser and a second app using the engine.
- 2026-12-28T01:51Z OS confirmed that a named update or install may change a second app’s extension without a separate shared job. This also applies to runtimes and languages. Use a fresh List to see the result for all the affected apps.
  - The two proposed flags are enough to describe the action. Count affected apps separately from downloads. Keep the number of bytes unknown when there is no total.
- 2026-12-28T01:51Z checked: Report any conflict to the OS coordinator before implementation. Separate words, shared download counts and restart policy.
- 2026-12-28T01:51Z done

## Result

The proposed flags work for an update at the same app version. OS agreed to check freshness across shared builds. Apps recorded two wording changes for design review. T2277 covers the missed refresh. This review used source only.
