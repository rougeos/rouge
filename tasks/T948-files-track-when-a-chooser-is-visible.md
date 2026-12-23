---
id: T948
title: Files — Track when a chooser is visible and ready to confirm
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:49Z
parent: T659
---

## Goal

The desktop needs to know whether Files is preparing a dialog, waiting for the person or handing over a choice. A delayed opening should not accept a key or click meant for another window.

Follow Kit T935. Only the first presented frame of this dialog starts its 500 ms delay. Restart that delay if the dialog gets keyboard focus without a pointer press. Keep cancellation immediate, even before a frame.

## Done when

- [ ] Report each request from preparation through first presentation, handoff, retry and close. Keep concurrent dialogs independent and ignore late events after caller loss or shutdown.
- [ ] Check 499 and 500 ms with a controlled clock. Refuse a held key, a press begun too early and repeat input across refocus. Check the default button, double press and assistive action without delaying Escape or Cancel.
- [ ] When a caller suggests where to save, show the whole destination before confirmation. Review in T659 and check the actual per-window signals with Kit T664 and T935 on both Linux targets.
