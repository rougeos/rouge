---
id: T2850
title: Dock: an open app that is removed keeps its icon until it closes
status: in-progress
owner: t2850-removed-icon
area: kit
created: 2026-12-31
updated: 2026-12-31T20:12Z
---

## Goal

An app that is removed while it is open keeps its icon and its name in the dock until its last window closes.

Seen on the test PC with image 33 (desktop 81), in the Apps coordinator's check of T851: Text Editor was removed in Software while it was open. Its icon in the dock turned into the one for an app with no icon.

By the look of it, the dock reads the icon from the list of installed apps, and the app is no longer in it. The same is likely in the window switcher and the menu bar.

Small and seldom seen: after what is waiting for the 84th build.

## Done when

- [ ] An open app that is removed keeps its icon and name in the dock, the window switcher and the menu bar until its last window closes
- [ ] After that it is gone, also where the person had kept it in the dock, or the task says what stays there and why
- [ ] An app that is removed and installed again while it is open shows the new icon

## Log

- 2026-12-31T20:01Z started
- 2026-12-31T20:01Z Found: the dock, the switcher and the menu bar all read names and icons from one source, apps.names. A removed app leaves it at once, so its open windows lose icon and name. Repair: one store in shell-app-states that keeps an app's last row while it has a window.
- 2026-12-31T20:12Z Commits on kit/t2850-removed-icon. Hosted, arm64 and x86_64: unit tests and typecheck pass; 12 faults put in one at a time (keeping, letting go, reinstall, declared-only row, dock's kept filter, each part's reading) each turn a test red. Started the branch's kit run.
