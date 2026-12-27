---
id: D520
title: Ask what to keep when an app goes to Trash
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
  - specs/03-app-model.md
---

# D520 — Ask what to keep when an app goes to Trash

When someone moves a removable app to Trash in Files, ask whether to remove just the app or the app and its saved data.

**Status** — Decided on 2026-12-23 by the owner in T771.

## Context

The program and the account’s saved data are separate. An app with retained data can appear in the Apps list after removal.

## Options and rationale

The owner wants the person to choose between keeping the data and deleting it at removal time. This decision leaves the exact controls to the design round.

## Consequences

Files must obtain a choice before the system removes anything. Removing only the app leaves its data and settings. A missing size tells Files nothing about permission to erase data. Cancelling leaves the installation and data intact.

This supersedes no earlier decision. It concerns removing an app in Files. The platform’s handling of a deleted app directory remains in T770. Built-in apps remain installed.

## Specification

See [Apps in Files](../specs/16-files-app.md#apps-location-under-review) and the [app model](../specs/03-app-model.md).
