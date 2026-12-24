---
id: T1154
title: Files — Check when a copy from saved app data becomes visible
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:32Z
parent: T771
---

## Goal

OS proposes a fresh check after Show App Data confirmation and before a saved file is copied out. Consider a person copying a large document from a removed app while that app is installed again. Inspect when the new name appears and when a changed source record can still stop the copy.

T1152 established which data belongs to an app. Use only generated examples and the existing copy contract to see what can be done. Never remove a published destination. This is an assessment only.

## Done when

- [ ] Trace a normal copy, a shared copy, a name collision, a cancellation and a changed record at the end. Distinguish a finished copy from an unpublished one. Include any behavior that differs by platform.
- [ ] Report what the existing Kit and OS operations can guarantee. Identify the smallest missing piece and any product choice before changing the design.

## Log

- 2026-12-24T01:32Z started
- 2026-12-24T01:32Z Reading Kit’s copy contract beside the OS proposal in T770. A visible destination may already have been edited or replaced. No trial will remove that destination.
