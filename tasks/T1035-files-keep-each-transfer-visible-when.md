---
id: T1035
title: Files — Keep each transfer visible when the last browser closes beside a dialog
status: queued
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:45Z
parent: T856
---

## Goal

D524 counts open browsers. A file chooser and a separate transfer can still be visible when the last browser closes. Check the handoff against the accepted Kit T820 window contract while the real windows are being built.

Use the process queue, measured rates and shared Keep Both proposals with controlled windows. Leave the visual round and the choice of how to route a new folder request separate.

## Done when

- [ ] Exercise two browsers, a dialog, a separate transfer and collapsed work together. Close each browser, reopen one and finish or cancel jobs. Check that pending work always has a visible home and no operation runs twice.
- [ ] Hold a conflict across the handoff. Check its exact proposed name, individual and combined speed, delayed close and resize events and cancellation of the dialog. Distinguish measured queue behavior from modeled window events and send missing capabilities to Kit.
