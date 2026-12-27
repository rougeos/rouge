---
id: T2176
title: Files — Keep the Save name until the destination is handed over
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:27Z
parent: T659
---

## Goal

The T2174 trial lost the name when a disk closed just after dismissal. Trace the choice from Files through Kit to the portal. Find the last point where Files can still keep that Save request open.

Try the smallest change in the private copy if Files can do it alone. Otherwise show exactly what Kit or the portal would have to report. Never send a second answer or choose a new destination for the person.

## Done when

- [ ] Distinguish losing the disk before Files returns, before Kit settles the request and after the portal takes it. Show who can still recover the name at each point.
- [ ] Check one late failure against a successful Save and caller cancellation, using generated replies. Show that the same request cannot settle twice and its choices are released or handed over once.

## Log

- 2026-12-27T19:27Z started
