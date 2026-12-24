---
id: T1335
title: Image: the desktop's next pin, at Kit's ninth joint build
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T08:49Z
---

## Goal

The desktop's next pin after T1321: Kit's ninth joint build (424c7cddf), once Kit has it on main.

It brings the Store's and Settings' first real installs and removals (T1254, T1273, T1279), windows that come back where they were (T426, first step) and GTK 3 apps that come forward when they are opened (T1296).

## Done when

- [ ] The image is built at the commit Kit landed, with all suites green
- [ ] The Store installs, opens and removes a test app in the image's own test, through the apps service
- [ ] The compositor's folder for its state exists with mode 0700 and nothing else of a person is written there
- [ ] Apps and Kit are told, with what an app's author notices

## Log

- 2026-12-24T08:49Z The ninth build is on main: 175e31b88 (Kit's #9753). It can start when T1321 is pushed.
  - In it: the compositor's own state folder; the session manager for every app; DESKTOP_STARTUP_ID beside XDG_ACTIVATION_TOKEN in rouge-dev-app; app jobs (T1254) with the Store, Files and Settings that use them.
  - Asked for with it: one real install, update and removal through those jobs in the image's test, since Kit has only tried them against example answers.
  - On the test PC afterwards: kit/tests/bench/launcher_lab.py once more, for the launcher's icons.
  - The renderer's pin does not move.
