---
id: T1069
title: Files — Connect Open and Save requests to the shared chooser
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:48Z
parent: T659
---

## Goal

Prepare the Files side of the Kit file request interface, using the existing dialog controller. A sandboxed application needs a real destination that survives closing the application.

Accept Open for one or several files, filters and a single Save. Leave folder access and saving several names out. Keep the portal disabled until Files can put the chooser on screen.

## Done when

- [ ] Map Kit requests to the process session and pass presentation metadata to the future window. Track each request from arrival to dismissal, including a caller that leaves. Keep Cancel available during matching and choice checks.
- [ ] Return only the confirmed choice from the same attempt. Release abandoned choices once. Exercise distinct byte names, filters, Save and Replace, slow replies, concurrent callers and shutdown with the public Kit interface.
- [ ] Check types, existing Files behavior and the new nonvisual adapter. Verify both Linux targets with Kit and land. Leave the T659 design and installed desktop verification separate.

## Log

- 2026-12-23T21:46Z started
- 2026-12-23T21:48Z The public Kit interface supplies the request metadata, opaque choice and caller signal. The session already checks identities and owns cancellation. Adding a per-dialog presentation callback and a stable snapshot for the future presenter. The handoff stays listed until settlement.
