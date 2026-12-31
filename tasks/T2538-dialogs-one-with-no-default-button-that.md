---
id: T2538
title: Dialogs: one with no default button, that takes no press meant for something else
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:33Z
---

## Goal

Settings needs it to pair a Bluetooth device: a question that comes by itself, while the person may be typing or clicking (asked for by the apps coordinator, 2026-12-29).

Today Return always presses a dialog's default button.

The desktop's own questions have the same guard already (the question when memory runs out). The library's dialog should take it from there, so that there is one way.

## Done when

- [x] A dialog can say that it has no default button: Return does nothing, Escape cancels, and a screen reader is told so
- [x] Its buttons take a press only a moment after the dialog is on the screen, counted from when it is shown and not from when it was made
- [x] Seen in a check: a Return and a click that were on their way as the dialog came do nothing

## Log

- 2026-12-29T04:59Z assigned: t2538-no-default
- 2026-12-29T05:02Z started
- 2026-12-29T05:02Z Built on kit/t2538-no-default: Dialog hasNoDefaultButton and isUnasked; the half-second rule moved to components/in-sight, used by the card and disk flows; presses in app windows now carry their down time (native). Checking on hosted runners.
- 2026-12-29T05:46Z Done on kit/t2538-no-default (4b42a76127), for kit-coordinator to review. arm64 and x86_64: dialog parts and unit tests green (gh-52455002241, gh-52455032806); memory, disk and questions parts green (gh-52457293059, gh-52457313795). Three planted faults seen red (gh-52453461905).
- 2026-12-29T05:46Z checked: A dialog can say that it has no default button: Return does nothing, Escape cancels, and a screen reader is told so
- 2026-12-29T05:46Z checked: Its buttons take a press only a moment after the dialog is on the screen, counted from when it is shown and not from when it was made
- 2026-12-29T05:46Z checked: Seen in a check: a Return and a click that were on their way as the dialog came do nothing
- 2026-12-29T05:48Z Read and joined into kit/joint-70. For apps: isUnasked and hasNoDefaultButton of Dialog; checked on both processors, three faults red.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:33Z done

## Result

A dialog may come by itself, and takes a press only once it has been in sight for half a second. On main with the 70th build (b3ec38d0c7).
