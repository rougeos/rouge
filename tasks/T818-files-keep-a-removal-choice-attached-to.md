---
id: T818
title: Files — Keep a removal choice attached to the app that was confirmed
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:42Z
parent: T771
---

## Goal

Before the live app list is used in T771, check that a removal prompt can never follow a changing selection, publisher or replacement installation. Unknown data size must still allow keeping saved work. A built-in app is never a removable app.

Use generated records and a controlled recipient only. T770 and T807 own removal. Do not introduce a separate uninstall path or change the design round.

## Done when

- [ ] Check keep, explicit removal of data, cancel, an unknown size, no saved data, built-in and already removed apps. Confirm that changing the selection or replacing the installation cannot reuse a previous choice.
- [ ] Convey the required identity and refusal cases to OS and Kit. Confirm one request at most, no retry after uncertain delivery and an unchanged original after cancel. Hand off any missing platform capability before live integration.

## Log

- 2026-12-23T12:42Z Asked OS and Kit how to reject an outdated choice when an installation changes under the same app ID. A displayed size or ID alone is not evidence of the original installation.
