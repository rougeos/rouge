---
id: D149
title: Cloud services for apps to sync their data, in the manner of iCloud sync
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D150, D500]
refines: [D139]
specs:
  - specs/00-vision.md
---

# D149: Cloud services for apps to sync their data

Rouge offers cloud services that apps use to sync their data between a user's machines, in the manner of iCloud sync.

**Status:** decided on 2026-12-15 by the owner, as a goal. Not designed or built ([Q148](../specs/open-questions.md)).

## The decision, in the owner's words

Among six goals given together:

> "To add to the overall goals: a systemwide emoji picker that works in all text fields. Also, 2fa code autofill from the messaging app. Also: autofill API for 3rd party password managers. Also: our own password manager. Also: cloud services for apps to sync data (like iCloud sync). Also: a self-hosted server for people who want the cloud services without going through us."

This record covers the fifth. The sixth, a self-hosted server, is [D150](D150-self-hosted-server.md).

## Context

Cloud services were already expected: D139 says they may exist and may not be open, D120 holds recovery keys through them, and D121 moves signing to a cloud-held key over time. This is the first one stated as a service for apps.

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared. "Like iCloud sync" is the owner's reference point.

## What it costs, and what is not known

The orchestrator's observations.

- **It is a service to run for as long as the product exists,** with accounts, storage, cost per user and someone on call. How it is paid for is not decided.
- **What syncs.** Each app's data lives in its own folder (D32), and first-party apps are built on a SQLite database that drives the UI (D41, [specs/10-reactive-data.md](../specs/10-reactive-data.md)). Syncing files, syncing a database, and syncing settings are three different problems. Not decided.
- **Who can read it.** Whether the service can read users' data or only ciphertext (end-to-end encryption) is the most important design choice and is not made. The promise that a user's data lives in their folder argues for the service never being able to read it; that is the orchestrator's reading, not a decision.
- **Third-party apps** need an API they can adopt and a reason to. Flatpak apps from Flathub will not use it unless it is easy or automatic (for example syncing an app's data folder as a whole).
- **Conflicts.** Two machines changing the same data offline have to merge. This is where sync systems fail users.
- **A self-hosted server (D150) means the protocol is a public interface,** whatever the licence of our own server.

## Relation to other decisions

[D500](D500-account-providers-and-protocol-adapters.md) adds the owner’s direction of 2026-12-21. Our adapters will use the signed-in system account without a second account setup. The authorization design remains open (Q501).

- D139: cloud services may be closed. D150: the same services, self-hosted.
- D116 (backup) is separate: backup restores a machine, sync keeps machines in step.
- The settings-file proposal (Q133) mentions sync of settings as a later use.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q148](../specs/open-questions.md).
