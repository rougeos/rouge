---
id: T2953
title: Allow regular controls throughout the Add Environment dialog
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2726
---

## Goal

Settings can give the Name, Base Image and folder controls an explicit size. The two buttons drawn by Dialog still use the large size. The owner wants the regular size for this dialog.

Owner in T2726 on December 31, 2026

“For the create environment dialog: use regular size controls.”

A minimal example is a Dialog containing one TextInput with size="regular". Its field is 24 pt high and its two actions are 28 pt high. Keep the default in other dialogs from T286.

## Done when

- [x] Settings can request regular controls in the whole Add Environment dialog. Its actions and fields match. Other dialogs keep their existing default.
- [x] Check the explicit size, the default and a popover inside each. Tell Apps what to use.

## Log

- 2026-12-31T12:21Z The shape is agreed with Apps: a dialog takes size="regular", and all its controls and buttons follow. Other dialogs stay large.
  - Apps tries it in the preview of T2726. After the owner's yes Kit adds the checks and lands it with the desktop's 87th build.
- 2026-12-31T13:10Z assigned: t2953-dialog-size
- 2026-12-31T13:10Z The owner approved the preview with this size in T2726, 2026-12-31 12:59Z: "Great. Ship it!" Apps' change is taken as it is. Its checks and the design page are being added for build 87.
- 2026-12-31T13:10Z started
- 2026-12-31T13:16Z Checks written: kit/packages/components/test/dialogs.py now reads a regular dialog (fields, cancel, default, second choice, wide and narrow, with and without a default, popover, menu and select list inside). Canvas entry 'Dialog: regular controls', design page and change note added. Branch kit/t2953-dialog-size, 2001726ad6. Red and green run and a whole kit run are started.
- 2026-12-31T13:25Z Red and green on a hosted arm64 runner (run 52971397528). Without the size in dialog.tsx, 4 checks fail: the regular dialog's controls, its three buttons with and without a default, and its select list stay 28 pt. With it, dialogs.py has 0 failures; dialog-choice and dialog-height pass too. Off-screen pictures of the canvas entry looked at in light and dark.
- 2026-12-31T13:53Z First whole run 52971401540: two faults of this change in pictures (the icon entry was too short, and a label with a descender measured 0.89 pt low), both fixed; behaviour-8 red on sound-menu.swipe, a known fault of the base. Merged kit/joint-87 for that fix and started the whole run again with x86_64.
- 2026-12-31T14:46Z Second whole run 52976737210 (e42962c568): every job green but two on the first try. canvas.switch (WindowAndToolbar first visit 105.6 ms, 6.34 frames at speed ratio 0.95) passed when the failed jobs were run again. first-frame.entries stays red on 'Playback bar' alone, a known fault of the base (T2902, repair not yet in kit/joint-87). Because of it the x86_64 test jobs did not run; only the x86_64 compositor, catalog reader and web engine did.
- 2026-12-31T14:55Z canvas.switch looked into for under an hour: no 100 ms timer on that page, not the collector; the time passes after the batch reaches the renderer. Written up as T2965. Branch head e42962c568; pictures are with the report to the coordinator.
- 2026-12-31T14:56Z Pictures looked at by the coordinator, code read, joined into build 87 (56b00b67f3). Its x86_64 checks come with 87's whole run.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T17:57Z No agent is at work on it: the piece is finished and in build 87 (7bc7500e27). Its desktop run 53009610166 is green; its framework run 53009606306 is going, nothing red so far. Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z checked: Settings can request regular controls in the whole Add Environment dialog. Its actions and fields match. Other dialogs keep their existing default.
- 2026-12-31T19:58Z checked: Check the explicit size, the default and a popover inside each. Tell Apps what to use.
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
A dialog takes regular controls, all of them and its buttons; every other dialog is as before. The owner approved the look in T2726.
