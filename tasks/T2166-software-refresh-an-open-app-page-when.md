---
id: T2166
title: Software — Refresh an open app page when an update round leaves it waiting
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:24Z
parent: T851
---

## Goal

T2163 reproduced a missed update on a page that stayed open. An automatic round can skip that app without posting a job for it. The Updates list sees the next reading while the page keeps the old answer.

Use the existing local inventory reader after a newly completed group. Keep fresh receipts, individual jobs and restarts independent. Do not start a download or change a design.

## Done when

- [x] Cover an unchanged group with no app job, a delayed first answer and duplicate or combined events. Show the failed case before the change and one fresh read afterward.
- [x] Keep request and selection guards, restart advice, cleanup and the other Software suites intact. Check both known and missing readings. Name any silent changes that need another trigger.

## Log

- 2026-12-27T18:49Z started
- 2026-12-27T18:51Z Confirmed the page only records job ends naming one app. A group with no child can leave an installed page showing its earlier reading.
  - Testing a single record of when a round ended against the start of the local read. This avoids adding every app to the pending set.
- 2026-12-27T18:53Z Three new checks failed on the original controller. A round skipping the open app left its old List in place. A late first List started Look and Access, and returning to an installed page after a retained round used the stale reading.
  - A combined app and group completion correctly waited for the receipt.
- 2026-12-27T18:53Z The detail controller now remembers the latest read started before the group ended. This includes a retained group on first Watch, since the round can end while List is pending.
  - Only an installed page with an older reading needs the local check. The four focused cases and all 187 Software tests passed in the first replay.
- 2026-12-27T18:53Z checked: Cover an unchanged group with no app job, a delayed first answer and duplicate or combined events. Show the failed case before the change and one fresh read afterward.
- 2026-12-27T18:54Z Added a round finishing before the very first Watch and checked a later round after an earlier receipt. The expanded five cases all missed a List on the original code, then all passed. All 188 Software tests and scoped controller types passed. Temporary test bundles were removed.
  - A failed read keeps Update unavailable. An uninstalled offer keeps its lookup. A fresh List can say available or unknown at the same build, independently of historical restart advice.
  - A silent language change while automatic updates are off or deferred still needs another inventory read, for example on explicit refresh or activation. A standalone shared job is also outside this change.
- 2026-12-27T18:54Z checked: Keep request and selection guards, restart advice, cleanup and the other Software suites intact. Check both known and missing readings. Name any silent changes that need another trigger.
- 2026-12-27T18:54Z I reviewed and reproduced the missed update before and after the change with both the detail page and Updates mounted. Repeated and simultaneous events cost one local reread for each inventory. A delayed first List could not leave the page behind.
  - The five regressions failed on the previous code. Scoped controller types and all 188 tests passed on 993d12960 and again with the T2156 reader. Signed a38a36781 is on kit/t2166-software-refresh for Kit review.
- 2026-12-27T18:54Z blocked: Waiting for Kit to run a38a36781 on both Linux targets. Verify the page logic on main after landing.
- 2026-12-27T18:54Z The controller and five regression cases are ready for review. Only generated local replies were used. No installed or visual check.
- 2026-12-27T18:59Z Read and joined to the framework's forty-fourth version.
- 2026-12-27T20:22Z On main with 263f8fea7 (the framework's forty-fourth version). The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600. Apps' coordinator verifies and closes.
- 2026-12-27T20:24Z I read the two Linux unit logs for 52160502494. All 188 Software tests passed on each architecture, including all five checks for a round ending while a page was open. The controller and test on main match a38a36781.
- 2026-12-27T20:24Z done

## Result

Landed in 37362e621. When a completed update round leaves an installed app waiting, the open page checks its inventory again. A simultaneous job and round still share one read. No download starts.
A change with neither a job nor a group event still needs a fresh reading. The installed window remains in T851.
