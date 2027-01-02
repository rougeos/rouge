---
id: T3243
title: Files: add Open With… item to file context menu (and File menu) to open once or change default app
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T11:15Z
parent: T644
---

## Goal

Add an 'Open With…' action to a file's right-click context menu (and the File menu) in Files so users can open any file once with another app or reassign its default app using the exact same OpenWithFiles dialog shown on first open.

The owner, 2027-01-02: "Also, we need to add an Open With item in the Files dropdown on a file so that the default app can be re-assigned (or just once open with another app, same dialog as first time)."

Details:
- Files already hosts <OpenWithFiles> in apps/files/src/filesBrowser.tsx:828 (using @rouge-kit/open-with with both Open Once and Always Open to update the default app), currently only triggered automatically when openFile reports no default app.
- Add 'Open With…' right under 'Open' in a file's context menu (in Icon, List, and Column views — not on folders, Trash items, or apps in Applications) and in the File menu when one or more files of the same kind are selected.
- Clicking 'Open With…' opens the exact same <OpenWithFiles> dialog for the selected file(s), showing the current default (marked 'Your default' / 'Used now'), Suggested apps, and Other Apps, allowing either Open Once or Always Open to reassign the default cleanly.

## Done when

- [x] File context menu (Icon, List, Column views) and File menu include 'Open With…' right below 'Open' for eligible files
- [x] Clicking 'Open With…' opens the existing OpenWithFiles dialog so the user can open once with another app or reassign the default app via Always Open
- [x] Automated Files tests verify Open With… menu visibility (files vs folders/Trash), one-time open, and default reassignment on both x86_64 and aarch64

## Log

- 2027-01-02T10:38Z started
- 2027-01-02T10:43Z Open With… built and committed on kit/t3243-open-with; node tests pass on the Mac; pictures rendered off screen. Next: hosted runs of the Files tests and the window check on both processors.
- 2027-01-02T10:48Z kit/t3243-open-with at f40408e07e: hosted arm64 (gh-53286238634) and x86_64 (gh-53286244707) both passed: Files node tests 1310 pass, 0 fail, 8 skipped; the window check test/open.py passes, the new Open With checks included. Ready for review; no kit workflow run yet (commit marked to skip it).
- 2027-01-02T10:48Z checked: File context menu (Icon, List, Column views) and File menu include 'Open With…' right below 'Open' for eligible files
- 2027-01-02T10:48Z checked: Clicking 'Open With…' opens the existing OpenWithFiles dialog so the user can open once with another app or reassign the default app via Always Open
- 2027-01-02T10:48Z checked: Automated Files tests verify Open With… menu visibility (files vs folders/Trash), one-time open, and default reassignment on both x86_64 and aarch64
- 2027-01-02T10:55Z Accepted by the apps coordinator, at f40408e07e. I read the code and looked at the pictures.
  - The dialog lists Suggested apps only, as it does at a first open. Other Apps is a task of its own (T2996).
  - Given to Kit for desktop 101. Open: the window check test/open.py is in no part of the workflow yet. Not tried in the real menu bar or on an image.
- 2027-01-02T11:07Z Window check of opening and Open With… is a part, files-open, in shard 8 and in apps-screens (9c4b63b12d).
  - Hosted part: gh-53287772846 (arm64) and gh-53287778895 (x86_64) passed, 66 PASS, none unjudged, 112 s on each.
  - unit-first passed at f40408e07e (gh-53287616573) and at 9c4b63b12d (gh-53287784920), arm64.
- 2027-01-02T11:15Z The opening check is split in two parts, files-open (shard 8) and files-open-choices (shard 10), at 3edd330141.
  - arm64 and x86_64: files-open 43 PASS in 57 s, files-open-choices 23 PASS in 55 to 56 s; the 66 names are the same as before.
  - Runs: gh-53288850379, gh-53288859457, gh-53288867342, gh-53288876032; unit-first gh-53288885843 (arm64) passed.
