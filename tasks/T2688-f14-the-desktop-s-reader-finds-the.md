---
id: T2688
title: F14: the desktop's reader finds the package of localized text
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:10Z
---

## Goal

The test of the App Store's service (F14) is red on main and on image 30.

The desktop's reader, which the test runs beside the service, now imports the package of localized text, and the test does not bring it. Nothing in the system is at fault.

## Done when

- [x] F14 passes on image 29 and on main

## Log

- 2026-12-30T02:20Z started
- 2026-12-30T02:20Z Repaired on base/store-reader-text: the test puts a small stand-in for the package beside the reader. Being tried on the test images 29 and 30.
- 2026-12-30T02:45Z All 34 checks of the group pass on the test images 29 and 30. It goes on main now; main's run is the last check.
- 2026-12-30T04:10Z checked: F14 passes on image 29 and on main
- 2026-12-30T04:10Z done
