---
id: T2850
title: Dock: an open app that is removed keeps its icon until it closes
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T02:46Z
---

## Goal

An app that is removed while it is open keeps its icon and its name in the dock until its last window closes.

Seen on the test PC with image 33 (desktop 81), in the Apps coordinator's check of T851: Text Editor was removed in Software while it was open. Its icon in the dock turned into the one for an app with no icon.

By the look of it, the dock reads the icon from the list of installed apps, and the app is no longer in it. The same is likely in the window switcher and the menu bar.

Small and seldom seen: after what is waiting for the 84th build.

## Done when

- [x] An open app that is removed keeps its icon and name in the dock, the window switcher and the menu bar until its last window closes
- [x] After that it is gone, also where the person had kept it in the dock, or the task says what stays there and why
- [x] An app that is removed and installed again while it is open shows the new icon

## Log

- 2026-12-31T20:01Z started
- 2026-12-31T20:01Z Found: the dock, the switcher and the menu bar all read names and icons from one source, apps.names. A removed app leaves it at once, so its open windows lose icon and name. Repair: one store in shell-app-states that keeps an app's last row while it has a window.
- 2026-12-31T20:12Z Commits on kit/t2850-removed-icon. Hosted, arm64 and x86_64: unit tests and typecheck pass; 12 faults put in one at a time (keeping, letting go, reinstall, declared-only row, dock's kept filter, each part's reading) each turn a test red. Started the branch's kit run.
- 2026-12-31T21:28Z Kit run 53031413928 on f7c9bc3dfb passed on arm64 and x86_64, no failures.
  - A removed app that was kept in the dock: once its last window closes it is not drawn. Its id stays in the kept list, so it comes back in the same place if it is installed again. That is what the dock did before this change.
  - Still open: the recording sign's list (shared with the lock screen), the questions and the notices read apps.names as before. Not tried with a real removal on a machine.
- 2026-12-31T21:28Z checked: After that it is gone, also where the person had kept it in the dock, or the task says what stays there and why
- 2026-12-31T21:28Z checked: An app that is removed and installed again while it is open shows the new icon
- 2026-12-31T21:28Z checked: An open app that is removed keeps its icon and name in the dock, the window switcher and the menu bar until its last window closes
- 2026-12-31T21:28Z assigned: kit-coordinator
- 2026-12-31T21:28Z Read by the coordinator and joined into build 88. Its whole run 53031413928 is green on both processors.
  - The picture itself outlives the removal: the desktop keeps the icons of open apps decoded, and this keeps the app among them.
  - Left as they are: the list behind the recording sign names a removed app by its id; after a restart of the desktop the old icon is gone. A removed app's kept place in the dock stays reserved for when it is installed again, as before.
  - Not tried: a real removal, on an image.
- 2027-01-01T02:46Z On main with the 88th desktop build (ab0611d25c), green on both processors. It stays open until it is seen on image 38.
