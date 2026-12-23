---
id: T496
title: Notes — Edit and reopen a note in a local library
status: in-progress
owner: apps-t496
area: apps
created: 2026-12-22
updated: 2026-12-23T11:59Z
parent: T118
---

## Goal

Start with durable notes in one local library. Preserve library identity so a second library can use a different adapter. Review Q209 before sharing code with another app.

## Done when

- [ ] An edit appears in the same render cycle and survives a restart. The same note ID in a second library resolves independently.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:58Z assigned: apps-t496
- 2026-12-23T11:59Z started: Tracing the local edit and reopen path, including two libraries with the same note ID.
