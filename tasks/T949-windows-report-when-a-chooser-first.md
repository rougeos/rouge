---
id: T949
title: Windows — Report when a chooser first appears and how it gains focus
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T17:49Z
parent: T664
---

## Goal

T935 requires Files to tell the desktop when a particular dialog is on screen. Files also needs to ignore confirmation for 500 ms after that frame or when focus returns without a press on the dialog.

Two dialogs may live beside a Files browser. The browser can paint first. A callback on the next commit of the shared renderer cannot tell us which window is visible. Show Apps the supported per-window signals, including how to reject held keys and clicks carried over from the caller.

## Done when

- [ ] Confirm the public signal for first presentation of a specific window, focus with or without a pointer press and a key already held. Identify any missing operation with Apps.
- [ ] Use two windows and a delayed dialog. No event from the other window can start its clock. Verify keyboard, pointer and accessible confirmation under T935. Tell Apps how to wire it.
