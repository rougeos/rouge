---
id: T1032
title: Image test: an app without a window follows the session, and survives a compositor that restarts
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T08:24Z
---

## Goal

An app that stays running without a window (Files) starts and stops with the graphical session, and comes back when the compositor has crashed and started again. The framework writes the unit so since T574. A trial shows it with a real user manager (hosted run 51431088098, arm64): four ends of the compositor in 4.8 s, the app stopped and came back each time, a launch then showed its window in 0.15 s, and the app ended with the session.

The image's own test should show the same, with the image's session and the installed Files. The script to start from is kit/tests/ci/t574/check.py on the branch kit/t574-user-manager (47413d9dd), a trial branch that does not land.

What is different on the image:
- The image's compositor has a start limit (3 in 60 s), so four quick ends would end the session. A drop-in without the limit, for this test only, keeps the case.
- Files and its units are installed there. The script's part that writes them goes, and so does its stand-in for the user manager.
- The two contrast cases change the unit: a drop-in or a copy under the user's own units, taken away after.

Once the base's pin for Files holds T574's change, the image's own drop-in at-sign-in.conf for Files, and its line in the element, can go. The link in graphical-session.target.wants must stay.

## Done when

- [x] The image's test ends the compositor four times in a minute, and Files comes back each time and shows its window at a launch
- [x] Files ends with the session, and the test is seen to fail without the unit's two lines
- [x] The image's own drop-in for Files is gone, once the pin holds T574

## Log

- 2026-12-24T08:24Z checked: The image's test ends the compositor four times in a minute, and Files comes back each time and shows its window at a launch
- 2026-12-24T08:24Z checked: Files ends with the session, and the test is seen to fail without the unit's two lines
- 2026-12-24T08:24Z checked: The image's own drop-in for Files is gone, once the pin holds T574
- 2026-12-24T08:24Z done

## Result

In every full run of main since 2026-12-23, in test G8: the compositor is killed four times, Files comes back each time and shows its window at a launch; a copy of its unit without the two lines fails. The image's own drop-in is gone, the unit has the lines itself.
