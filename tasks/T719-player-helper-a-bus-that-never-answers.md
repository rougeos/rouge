---
id: T719
title: Player helper: a bus that never answers must not hold it
status: queued
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T10:22Z
---

## Goal

The player helper waits for the session bus's greeting with no limit, and does not look at its input meanwhile. If a bus takes the connection and never answers, the helper writes nothing and stays running after its app has gone.

Found while checking the artwork (T677), with a test bus that did just that. It is on main too.

## Done when

- [ ] With a bus that takes the connection and never answers, the source says within a few seconds that there is no service
- [ ] The helper ends when its app goes, at any moment of its start
