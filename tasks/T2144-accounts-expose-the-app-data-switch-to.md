---
id: T2144
title: Accounts — Expose the app data switch to Settings and Files
status: done
owner: apps-store-writer
area: kit
created: 2026-12-27
updated: 2026-12-27T20:51Z
parent: T1607
---

## Goal

Extend the shared account reader from T1830 and the account calls for T1607. Settings needs the saved value and permission to change it separately. Files reads the value and revision for its own account.

A person can have editing off with permission to enable it or on with permission only to disable it. An older image omits the value. Preserve the whole account list in that case and read the value as off.

## Done when

- [x] Check the OS examples, including absent, on and off values and the independent allowed action. Let Files detect a stale or changed own row across two windows.
- [x] Expose SetAppDataChanges(account, revision, app_data_changes) with no password. Check changed, not_allowed and the later desktop refusal declined. Report the API and which stages remain unavailable.

## Log

- 2026-12-27T17:12Z The words of the interface are agreed with OS and Apps. Begins when the base's branch has the interface file and its examples.
- 2026-12-27T17:27Z The base's interface and examples stand on base/app-data-switch (a72bd1006). Apps begins; it lands after the base's branch, because the copy of the examples must equal the one on main.
- 2026-12-27T17:28Z assigned: apps-store-writer
- 2026-12-27T17:28Z Kit requested the reader, call and tests from Apps. Prepare kit/t2144-app-data from main using a72bd1006 for the examples. Kit reviews for joint 44 after T1607. No change to either app in this step.
- 2026-12-27T17:31Z started
- 2026-12-27T17:32Z Read the interface and examples at a72bd1006. Each row carries a saved value and a separate permission to switch it. The reply carries the revision for that call.
  - The same interface includes two optional language fields from T172. I will account for them in the checks and leave the language API unchanged.
- 2026-12-27T17:34Z Added the two account fields, the password-free setAppDataChanges call and the generated service behavior. Added a two-window watch check, stale on, older off, and late and lost replies.
  - The tests will run against a scratch copy of the OS interface and examples at a72bd1006.
- 2026-12-27T17:35Z The system package type check and all 48 tests across accountsList, accountsCalls, accountsService and stateFile passed locally. No test was skipped. Kit’s copied examples match a72bd1006 byte for byte.
  - Both subscribers saw permission change at the same revision and lost the old row together. A delayed success at 8 left the list showing off at 9.
- 2026-12-27T17:35Z checked: Check the OS examples, including absent, on and off values and the independent allowed action. Let Files detect a stale or changed own row across two windows.
- 2026-12-27T17:36Z Use accountsService.setAppDataChanges({ id, revision, hasAppDataChanges }) without a password. Read the current setting and maySwitchAppDataChanges separately on the latest list. Files needs the latest own row.
  - The checks distinguish changed, notAllowed, declined, notSent and notKnown. The desktop approval at stage 5 was simulated. An installed service and both apps remain to be checked.
  - Ready for Kit review on kit/t2144-app-data after T1607. The Apps coordinator independently replayed all 48 checks.
- 2026-12-27T17:36Z checked: Expose SetAppDataChanges(account, revision, app_data_changes) with no password. Check changed, not_allowed and the later desktop refusal declined. Report the API and which stages remain unavailable.
- 2026-12-27T17:38Z Apps reviewed and pushed the signed ff24632d0 on kit/t2144-app-data for joint 44. Our replay passed the system types and 48 tests with the OS examples at a72bd1006. A late success at revision 8 left the newer off reading at 9.
  - Kit can integrate after T1607 lands with the same examples. We accounted for T172 in the test without changing the language API. The installed service and both apps still need checking.
- 2026-12-27T18:17Z Read together with T2154 at 3f32c72ba and accepted for the forty-fourth version. It lands after the base's T1607, whose example file a test compares.
- 2026-12-27T19:00Z OS and Kit plan one landing with OS group 14. Main merges cleanly into 3f32c72ba. The OS branch itself has an earlier T172 change to two Kit test files.
  - Check both against the final examples and interface at a124b262c and keep the exact field checks.
- 2026-12-27T19:07Z Merged main 927774d97 and added T2170 in b4426fca6 for OS group 14. The account reader and Change now cover additional languages and regional formats directly.
  - The two Kit files that conflict with OS a124b262c match the service when taken from b4426fca6. The local merge passed the system type check and all 82 tests. Sent OS and Kit the signed head and resolution.
- 2026-12-27T20:47Z The base's fourteenth build is green in all its jobs (base run 52159072118, framework run 52162628015). It lands next; then this is closed.
- 2026-12-27T20:51Z done

## Result

On `main` with the base's fourteenth version (8cfe21dde). Settings and Files can read whether a person may change the data of apps, and Settings can set it. A person who is no administrator is refused until the question for an administrator's password is built (T878).
