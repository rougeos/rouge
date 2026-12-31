---
id: T2953
title: Allow regular controls throughout the Add Environment dialog
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:21Z
parent: T2726
---

## Goal

Settings can give the Name, Base Image and folder controls an explicit size. The two buttons drawn by Dialog still use the large size. The owner wants the regular size for this dialog.

Owner in T2726 on December 31, 2026

“For the create environment dialog: use regular size controls.”

A minimal example is a Dialog containing one TextInput with size="regular". Its field is 24 pt high and its two actions are 28 pt high. Keep the default in other dialogs from T286.

## Done when

- [ ] Settings can request regular controls in the whole Add Environment dialog. Its actions and fields match. Other dialogs keep their existing default.
- [ ] Check the explicit size, the default and a popover inside each. Tell Apps what to use.

## Log

- 2026-12-31T12:21Z The shape is agreed with Apps: a dialog takes size="regular", and all its controls and buttons follow. Other dialogs stay large.
  - Apps tries it in the preview of T2726. After the owner's yes Kit adds the checks and lands it with the desktop's 87th build.
