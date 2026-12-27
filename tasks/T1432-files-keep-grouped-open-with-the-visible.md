---
id: T1432
title: Files — Keep grouped Open with the visible documents
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T644
---

## Goal

T1431 found that grouped Open can send two paths to a replacement folder while the previous listing is on screen. Keep the group together and use the existing single-document checks as a reference. This is the Files controller used by the proposed document commands.

## Done when

- [x] An invalidated selection submits no paths. Live and refreshed groups still open exactly once, in the original order, with duplicate names handled as before.
- [x] A late reply cannot attach to a replacement selection. Keep explicit cancellation and the distinction between navigation and withdrawal. Exercise both ordinary changes and a refresh that preserves identical rows.

## Log

- 2026-12-24T12:05Z started
- 2026-12-24T12:06Z The existing job compares ordered row objects. I will check the displayed folder listing and window state at the group press, outside that job identity. This keeps delivery and cancellation independent of an unrelated refresh.
- 2026-12-24T12:06Z Four new checks fail on the base. A stale group reached the recorder during a held refresh, after cache replacement with identical rows and after a selection change before rendering. Retiring a late reply after both rows change already works.
- 2026-12-24T12:07Z All 76 document checks pass. The broader Mac group passed 169 with 13 skips, including unchanged coverage of duplicates, noAnswer, explicit Cancel, navigation and closure. Files types passed.
  - All 71 recording cases passed with generated APFS folders. Held groups submitted no requests. A group already sent kept its two answers when a sibling changed. A replacement retired a late reply without giving up the request.
- 2026-12-24T12:07Z checked: An invalidated selection submits no paths. Live and refreshed groups still open exactly once, in the original order, with duplicate names handled as before.
- 2026-12-24T12:07Z checked: A late reply cannot attach to a replacement selection. Keep explicit cancellation and the distinction between navigation and withdrawal. Exercise both ordinary changes and a refresh that preserves identical rows.
- 2026-12-24T12:08Z The replay changed exactly six of 68 matching T1431 observations, all stale groups. Three additional sibling controls passed. Replay and review patch are under build/t1432. No change to the current browser, highlight policy or handoff after submission.
- 2026-12-24T12:08Z blocked: Waiting for Apps review of the controller and focused tests.
- 2026-12-24T12:08Z I reproduced four failures on the previous version. On 407d7c262, all six stale presses made no request. The other 62 comparable traces stayed identical and three extra controls passed. This check covers the press, while T1434 follows a change inside the same parent after a request.
- 2026-12-24T12:08Z blocked: Reviewed and signed for the next combined Linux checks and landing.
- 2026-12-24T12:09Z The two Open corrections together on 9c03aea91 passed 855 applicable tests and skipped two no-helper cases on Linux arm64. That includes all five new cases. No workflow started for these two alone.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: T1435 is checking the five reviewed changes together in 51586620078 at 080c3257c. Awaiting both Linux results and comparison on main.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z Verified 407d7c262 in the combined change 080c3257c. Run 51586620078 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at efb00ccaa with that build. T1435 records the jobs.
- 2026-12-24T13:21Z done

## Result

Files checks the whole document selection against the current folder before dispatch. A stale group sends no paths, and a late reply cannot act on its replacement. Landed in efb00ccaa.
