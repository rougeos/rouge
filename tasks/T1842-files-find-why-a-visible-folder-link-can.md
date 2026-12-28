---
id: T1842
title: Files — Find why a visible folder link can stay disabled after refresh
status: done
owner: Files navigation agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:35Z
parent: T1841
---

## Goal

One T1841 Mac replay timed out at navigation.test.mjs line 1132. A folder link reported as visible once stayed disabled after an unchanged refresh. The same test then passed alone three times each with the original and revised launcher.

Trace listing, watch and visible range events using generated folders in a private archive. Find out if the person could see a disabled link in the chooser or if the test has an extra watcher event. Leave launcher and preview changes separate.

## Done when

- [x] Compare the parent and revised code in the affected area. Try a controlled late watch event as well as the manual invalidation. Distinguish a changed snapshot, a missed check and a stale link.
- [x] Report the smallest failing order or what is still unknown. If reproducible, propose a private correction and demonstrate that it still catches a real missed check. Do not lengthen waits or drop coverage.

## Log

- 2026-12-26T23:30Z started
- 2026-12-26T23:31Z The chooser, its test, useDialogLinks and the folder cache match the T1841 parent. The fixture calls session.open directly without sending a late restore.
  - FolderCache.linkedFolders shares a single wait across two freshness checks. An unchanged listing reuses its snapshot, so the chooser may never request the same keys again if the second check is discarded. Comparing that order against the single refresh and changed-listing cases.
- 2026-12-26T23:32Z Reproduced a lost hint on both f41c2e035 and 5e39f6fec. Delayed a real rename notification for the generated link until the lookup had checked its stamp. The one earlier refresh had already spent the only wait. Both reads returned the same listing and stamp, yet the successful hint was dropped. Only another range report enabled the link.
  - In the separate changed-listing control the old lookup was aborted and the second check correctly kept the link disabled. Ordinary Mac delivery passed here. No trace establishes which order caused the original timeout.
- 2026-12-26T23:32Z checked: Compare the parent and revised code in the affected area. Try a controlled late watch event as well as the manual invalidation. Distinguish a changed snapshot, a missed check and a stale link.
- 2026-12-26T23:33Z The new controlled regression failed on both original launchers. With one independent wait at each freshness check, the old watcher test and the new case both passed. The late Mac callback now finishes with Photos on the original range report after one lookup. No timer or retry was added.
- 2026-12-26T23:34Z I reproduced the failure on both revisions and saw the real delayed notification leave the link disabled with the original stamp and snapshot. The revised case enabled it after one lookup. Both unchanged cases caught the injected missed lookup. Strict types passed and 160 related tests passed with 21 platform skips.
- 2026-12-26T23:34Z The same lost hint occurs with the delayed rename delivered on another turn during lookup and its refresh still pending when the stamp returns. The candidate passed all five event controls. A deliberately skipped stale lookup failed both watcher tests, including the old assertion at line 1132.
  - Strict Files types passed. The launch, navigation and window-state suites passed 160 with 21 Mac skips. Recommend the small cache correction and regression, independently of T1841. The original timeout itself remains untraced. Linux checks remain for integration.
- 2026-12-26T23:34Z checked: Report the smallest failing order or what is still unknown. If reproducible, propose a private correction and demonstrate that it still catches a real missed check. Do not lengthen waits or drop coverage.
- 2026-12-26T23:35Z done

## Result

Both launchers lost a folder link if a second unchanged refresh arrived during the check. Waiting for the pending read at each end fixed the reproduced order with one lookup. There is no trace of the original Mac timeout. T1846 covers the signed change and Linux results.
