---
id: T2099
title: Files — Explain an incompatible database after a rollback
status: queued
owner: apps-restore-transfers
area: apps
created: 2026-12-27
updated: 2026-12-27T14:57Z
parent: T856
---

## Goal

When a person goes back to an earlier version, launching Files can fail before the app opens a window. D259 requires that Files leave a newer database alone and explain why it cannot open.

Trace the existing startup paths and Kit support. In a private trial use a generated newer database, then compare with an ordinary failure. Separate a visible launch from startup in the background and distinguish this case from an unavailable window reserve.

## Done when

- [ ] Identify where to report the version problem on visible Open, Activate and Restore without interrupting a background launch. Check how to answer a caller and avoid sending a false success.
- [ ] Report the smallest implementation or Kit request with evidence. Confirm the generated newer data stays intact. Leave the production window and design reviews unchanged.
