---
id: T2155
title: Settings — Distinguish the first permission dialog after reinstall
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:06Z
parent: T1743
---

## Goal

OS T1733 added two optional Access fields on its branch at 0c5584913. Check how Settings and Software read this response through the current Kit service. After an app is removed and installed again, a saved answer can belong to the earlier installation even if the app ID, source, branch and build are identical.

Try the T1743 Settings model with generated responses only. Keep the proposed list of declared permissions distinct from fields the branch actually supplies. No installed calls or UI changes.

## Done when

- [x] Check true, false, missing fields, unreadable answers and older service responses through Kit. Show what Software keeps and what Settings needs. Do not infer a permission request from a list of all possible permissions.
- [x] Exercise a reinstall with retained data and a delayed older response. Check that an earlier answer cannot apply to the new installation. Report any Kit or OS gap with a minimal repeatable example.

## Log

- 2026-12-27T17:58Z started
- 2026-12-27T17:59Z At 0c5584913 Access names first_start and first_start_missing independently of access, with no asks or installation field. Kit currently returns only the build and access.
  - List identifies a particular branch installation. The first question refers to the whole app folder. I will test changed List readings and delayed answers separately without equating these identifiers.
- 2026-12-27T18:02Z Ten generated and example Access replies passed through current Kit. Software can keep the access report independently. True, false and no first_start give identical values with the same report.
  - The existing Kit interface check passes on main and fails against 0c5584913 at Access.access_missing for answers-not-readable. The current reader translates that reason to not-known.
- 2026-12-27T18:03Z Software kept all ten access readings, including an unavailable report independently of the first question. Neither the package report nor the list of all known words identifies declarations. A true first_start alone cannot promise a dialog.
  - The normal local reread retired the previous page and rejected delayed Access. Selecting A, B, A also rejected both late replies. Giving useAppAccess alone an otherwise identical replacement List entry kept the old request alive.
- 2026-12-27T18:03Z checked: Check true, false, missing fields, unreadable answers and older service responses through Kit. Show what Software keeps and what Settings needs. Do not infer a permission request from a list of all possible permissions.
- 2026-12-27T18:05Z Both Settings models can show the earlier yes at 41 if the page misses a reinstall. An explicit refresh or a replacement reader showed only unanswered at 43. A delayed save at 41 did not apply and retired presses sent no new write.
  - Separately, a retained older answer survives a fresh read in the generated control. Kit drops Answers.App.asked and Access.first_start. Retire a visit on replacement and withhold older answers until the install is confirmed. No promises about a dialog until OS supplies declared words.
  - Private replay completed on Kit bee4fe85a and OS examples at 0c5584913. Installed behavior and change signals remain unverified.
- 2026-12-27T18:05Z checked: Exercise a reinstall with retained data and a delayed older response. Check that an earlier answer cannot apply to the new installation. Report any Kit or OS gap with a minimal repeatable example.
- 2026-12-27T18:05Z I repeated the generated run with both Settings models. Missing the reinstall let an old yes at revision 41 appear. A refresh or a new reader showed only unanswered at 43. The delayed change was refused without retry.
  - Software kept ten access reports. Its inventory refresh and a new selection retired pending work. Replacing the installation alone in useAppAccess did not. Kit T2156 tracks the missing first-start fields and interface test failure.
- 2026-12-27T18:06Z done

## Result

Both Settings trials could show an older answer if they missed a replacement. Refreshing or changing the reader rejected the delayed answer. The old save was refused without a retry. The repeated trace matched exactly.

The current Kit reader loses the first-start status. T2156 covers that gap. T1743 still needs the installed service and change signal. These trials used generated answers and left the UI unchanged.
