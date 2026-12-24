---
id: T1254
title: Kit — Read app jobs and carry installation identities for Store and Settings
status: queued
owner: unassigned
area: kit
created: 2026-12-24
updated: 2026-12-24T05:35Z
parent: T851
---

## Goal

The T516 service on base/apps-install (9b99af1b5, os/docs/apps-service.md) now describes the second half of the calls. Kit’s T817 surface still exposes List, Look, Access and Refresh only. Store T851 and Settings T852 need the rest to replace their simulated jobs and settings. Files T771 also needs the complete installation set.

For example, a stable and a beta installation share one app ID. List currently drops both the active installation identifier and the other branches. Remove needs them all, including after a reinstall. A Watch can report a completed job before the initiating call returns.

## Done when

- [ ] Coordinate the public types and timing with OS and Apps. Preserve missing coverage, installation IDs, other branches and open builds. An older response cannot assert that there are no other branches.
- [ ] Support Watch snapshots, job actions and the saved update switch through the existing Kit service interface. Include changed installations, an interrupted answer, cancellation, a background job returning to waiting and an unknown switch value. Keep app-data erasure separate.
- [ ] Check the actual service examples and prior readers on both Linux targets. Give Apps the revisions for early integration. Keep the signed Store connection and service delivery with OS.
