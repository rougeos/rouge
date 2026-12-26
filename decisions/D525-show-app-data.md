---
id: D525
title: Confirm before showing app data in Files
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D534, D535]
refines: []
specs:
  - specs/16-files-app.md
  - specs/17-first-party-apps.md
  - specs/03-app-model.md
---

# D525 — Confirm before showing app data in Files

After a person chooses Show App Data, Files warns them and asks for confirmation. The view is read-only by default, with an advanced setting for administrators to allow changes.

**Status** — Decided on 2026-12-23 by the owner in T778.

## Context

The Apps location can list both installed apps and apps removed with their data kept. Someone may need to recover a document from either one. Editing an app’s working files can damage its saved state, particularly when the app has a database open.

## Options and rationale

T778 offered browsing and copying out, editing when the app is closed, or showing only the space used. The owner chose read-only browsing as the default and explicitly requested both the warning and an administrator option to enable writing.

## Consequences

People can inspect and copy out their own saved data, settings and state after confirming. Cancelling leaves the Apps list in place. Installation and permission records, caches and temporary files stay outside the view.

Files enforces the default in its own interface. This leaves filesystem permissions and the limits on other apps’ Open and Save requests unchanged. The warning adds a step even for a read. On 26 December 2026 the owner refined the [per-account setting](D534-app-data-account-switch.md) and the [lifetime of an authorized copy](D535-authorized-recovery-copy.md).

This supersedes no earlier decision. [D520](D520-files-app-removal.md) governs the separate choice to keep or remove data.

## Specifications

See [Apps in Files](../specs/16-files-app.md#apps-location-under-review), [Settings](../specs/17-first-party-apps.md#storage-in-settings) and [the app model](../specs/03-app-model.md).
