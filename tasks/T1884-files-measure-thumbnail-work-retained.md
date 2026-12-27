---
id: T1884
title: Files — Measure thumbnail work retained after closing a listing
status: in-progress
owner: Files pictures agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:09Z
parent: T1625
---

## Goal

T1882 checked listing and detail reads. Exercise the thumbnail path used by the current Files browser when a scrolling window closes with work still pending. Keep a second reader open and verify its pictures continue to arrive.

Use generated files and the current queue. Compare cancellation with normal completion. Distinguish memory still in use by a visible viewer from an abandoned image.

## Done when

- [ ] Record live requests, released pictures, queued callbacks and work after closing during decode or retry. Repeat enough visits to identify growth or a steady bound. Include the path used on main without the optional persistent store.
- [ ] Give a small repeatable check and evidence of any failure. Keep a comparison fix private if needed. State limits for native memory and actual windows.

## Log

- 2026-12-27T01:09Z started
