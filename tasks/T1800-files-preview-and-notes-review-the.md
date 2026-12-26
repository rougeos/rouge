---
id: T1800
title: Files, Preview and Notes — Review the proposed app command format
status: queued
owner: Apps command review
area: apps
created: 2026-12-26
updated: 2026-12-26T21:30Z
parent: T1613
---

## Goal

Review the app side of the proposal in spec 38 against current Files, Preview and Notes. What can an app author reuse from a menu command and what information does the proposal still need for a reliable answer?

Use existing code and generated examples only. The permission choices in T1613 remain open. Do not expose an action, open a real window or connect a service.

## Done when

- [ ] Trace one concrete example in each app to its actual handler or intended design. Identify which window or document it acts on, when the work is complete and what happens if the target closes or changes. Distinguish shipped and planned behavior.
- [ ] Provide a small reproducible comparison over generated inputs where useful. Report the minimum changes needed to the proposal or Kit, and separate owner choices from app requirements. No new app interface or permissions.
