---
id: T1265
title: Files — Retire an app removal question when its selection goes away
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T771
---

## Goal

T1263 showed that checking just the latest rendered row can preserve a confirmation after an app disappears and comes back. Connect the existing Files list and removal model so each explicit selection and the first loss of the selected app retire earlier readings.
Keep this nonvisual. Use a supplied reader and simulated recipient. Do not add any path to real removal or erasure or open the preview.

## Done when

- [x] Use the current canonical row and a fresh installed list. Cover a removal and return inside one render, selection A to B to A, a delayed list, two identical names, hidden and system apps, an unavailable list, a changed branch and unmount. A stale answer cannot reach the recipient.
- [x] Keep launching independent of inventory and avoid background service calls when no removal is requested. Check Files types, controller structure, launch and removal tests. Identify remaining service, design and delivery work.

## Log

- 2026-12-24T05:52Z started
- 2026-12-24T05:53Z Using the same desktop subscription and exact visible-row check for launch and selection. An explicit selection returns its own removal request action without starting any call. Only that action asks the supplied reader, and an earlier action retires on the first loss of its selection.
- 2026-12-24T05:55Z The first scoped run passed Files types, Kit controller structure and all 22 installed-app and removal tests. Selecting or launching alone made no inventory call. The pending List and both answer callbacks retired on selection changes, source loss and unmount. Expanding the replay to the other Files launch checks.
- 2026-12-24T05:55Z The broader replay on macOS passed strict Files types and controller structure. Of 153 launch, document, installed app and removal checks, 143 passed and 10 require Linux. Replay with bash build/t1265/replay. Only useInstalledApps.ts and installedApps.test.mjs changed and the temporary Kit package overlay was removed exactly.
  - Kit T1254 including 58dc1475c is needed for integration. T771 still owns the screen and a real recipient must compare all installations again at delivery. A service-only change needs a fresh List or delivery check. Data association and any separate erasure stay with OS T770. No live calls or design changes.
- 2026-12-24T05:55Z checked: Use the current canonical row and a fresh installed list. Cover a removal and return inside one render, selection A to B to A, a delayed list, two identical names, hidden and system apps, an unavailable list, a changed branch and unmount. A stale answer cannot reach the recipient.
- 2026-12-24T05:55Z checked: Keep launching independent of inventory and avoid background service calls when no removal is requested. Check Files types, controller structure, launch and removal tests. Identify remaining service, design and delivery work.
- 2026-12-24T05:56Z Coordinator replay found a missed selection during a desktop refresh. With A and B still visible, adding a system app and selecting B before render left the earlier question for A open. The simulated recipient got a delete choice for A. No real action ran.
  - Retire the previous question and its pending read even if the clicked row now belongs to an older listing. Sent back for correction.
- 2026-12-24T05:57Z Coordinator review found that an explicit selection of a row invalidated by a just-published desktop list could leave the previous question usable. Moving the row check after retirement, retaining the binding guard and testing an open question and a pending List.
- 2026-12-24T05:57Z An explicit selection now retires the old question and held List before checking the clicked row. A stale binding cannot retire the new one. The new case passed alongside the independent coordinator reproduction, with zero deliveries. Scoped replay passed 144, with 10 Linux-only checks skipped. The coordinator replay added a 145th passing case. No temporary Kit changes in the worktree.
- 2026-12-24T05:57Z Signed 67126f11f on kit/t1265-files-selection after review. Replayed 145 passing checks including my extra selection during refresh. Ten Linux checks skipped on macOS. The old answer now closes with no delivery.
  - A change visible only to the system service still needs a fresh inventory or the final comparison at delivery. Real removal and erasure remain off.
- 2026-12-24T05:57Z blocked: Waiting for the shared run after Kit T1254 and Files T1258, followed by review on main.
- 2026-12-24T08:52Z blocked: Landed on main in 696dda96f. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 696dda96f. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

Files withdraws the question when the selection or the listing used for confirmation changes. Landed in 696dda96f.
