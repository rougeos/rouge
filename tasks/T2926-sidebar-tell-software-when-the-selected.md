---
id: T2926
title: Sidebar — Tell Software when the selected Library row is pressed again
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T851
---

## Goal

On the image 35 test PC, open Software, choose Library, open an app and press Library again. Nothing happens. Back still has a different job.

The smallest case is a Sidebar with Library selected and an onSelect handler. Press Library. At c21330eeac and c17a633701, the select handler in sidebar.tsx returns when the key equals the selection. The app’s browse handler never gets the press.

Give Software a way to act on an explicit press of the selected row. Preserve ordinary selection changes for other apps. Let Apps know the interface so it can check the installed path.

## Done when

- [ ] A deliberate press on Library while it is selected can return from an app page to its list. Keep the selected appearance on the page.
- [x] Check a different row and the selected row, keyboard navigation and activation, and an existing sidebar with no need for repeated presses. A focus change alone must not navigate.

## Log

- 2026-12-31T10:17Z assigned: t2926-sidebar-again
- 2026-12-31T10:19Z started
- 2026-12-31T10:19Z Built: the sidebar has a new optional handler for a press on the row that is selected already. Its check is written; next it runs on hosted runners, both processors.
- 2026-12-31T10:38Z First hosted runs on both processors: every case of the list behaves, and the check fails without the change. Two parts of the check stopped on their own mistake (waiting for a window with a turning spinner to be still); fixed, running again.
- 2026-12-31T10:48Z A real fault found by the check: pressing the turning spinner on the selected row counted as pressing the row. Fixed; running again on both processors, with the other sidebar checks.
- 2026-12-31T11:03Z Done on branch kit/t2926-sidebar-again, waiting for the coordinator to check and land it.
  - The sidebar now tells an app when the selected row is pressed again, by pointer, Return, Space or a screen reader. A double press counts once.
  - Checked on both processors on hosted runners, and the check fails without the change. Software still has to use it, so the first Done when item waits for that.
  - Apps needs to hear of it: onPressSelected, written up in kit/docs/changes/2026-12-31-T2926.md.
- 2026-12-31T11:03Z checked: Check a different row and the selected row, keyboard navigation and activation, and an existing sidebar with no need for repeated presses. A focus change alone must not navigate.
- 2026-12-31T11:09Z Read by the coordinator and accepted. In the 86th build together with Software's half (T851).
- 2026-12-31T11:09Z assigned: kit-coordinator
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: Apps' look at it in Software.
