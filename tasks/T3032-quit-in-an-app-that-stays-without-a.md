---
id: T3032
title: Quit in an app that stays without a window: the app is told that its windows close because of Quit
status: in-progress
owner: t3032-quit-reason
area: kit
created: 2027-01-01
updated: 2027-01-01T11:10Z
parent: T2769
---

## Goal

Seen on image 39, x86_64, four times of four: two Files windows of different sizes and folders are open, and the person quits Files with Command-Q or from the menu. Files then opens with one window at Home. The two are lost.

Files keeps the rows of its windows at a quit and at sign-out, and drops a row only when the person closes that window. Since T2754 Quit in an app that stays without a window closes each window with its own onClose. Files can’t tell this from a close by the person, so it drops all of them. Sign-out is right: both windows come back.

Asked for: the app learns, before or with the first onClose, that the windows close because of Quit. For example a reason given to onClose, or one call before them. It must hold for every way to quit: Command-Q, the app’s menu, the desktop’s menu under the app’s name and the dock.

Files then keeps the rows and opens all its windows again at the next start from the dock, as it does after sign-in.

## Done when

- [ ] An app that stays without a window can tell Quit from a close, for every way to quit
- [ ] A check covers two windows closed by Quit and one closed by the person

## Log

- 2027-01-01T10:48Z Taken for build 91 if it is ready in time. The form: onClose gets a reason, closed or quit, in the words that onClosing has already.
  - For a Quit from the dock or from the menu under the app's name the desktop has to tell the app, since it only closes the windows one by one today.
- 2027-01-01T10:49Z started
- 2027-01-01T10:53Z Form built: the shape protocol (already per window, offered to every app) gets a version 5 word, sent just before the compositor's close. Checks written first: the compositor's closing step and the kit part lifetime. Running them red before the change.
- 2027-01-01T10:55Z Red checks running on both processors (gh-53128313894, gh-53128323560). The change is committed on the branch; interface list, lints and the checks with it are running as hosted jobs.
- 2027-01-01T11:05Z Implemented and pushed on kit/t3032-quit-reason (no workflow run yet). Core interface list and its tests are green in a hosted job. Compositor closing step (red and green, both processors) and the framework's lints and types are running.
- 2027-01-01T11:10Z Compositor closing step seen red without the change and green with it (x86_64 and arm64; one wrong line in the check itself was fixed, being rerun). Kit part lifetime is running red and green in hosted jobs. Lints and type check pass; of the package tests one failed, being looked at.
