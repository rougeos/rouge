---
id: D150
title: A self-hosted server for people who want the cloud services without going through us
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D139, D149]
specs:
  - specs/00-vision.md
---

# D150: A self-hosted server for the cloud services

People who want Rouge's cloud services without going through us can run a server themselves.

**Status:** decided on 2026-12-15 by the owner, as a goal. Not designed or built ([Q148](../specs/open-questions.md)).

## The decision, in the owner's words

Among six goals given together:

> "To add to the overall goals: a systemwide emoji picker that works in all text fields. Also, 2fa code autofill from the messaging app. Also: autofill API for 3rd party password managers. Also: our own password manager. Also: cloud services for apps to sync data (like iCloud sync). Also: a self-hosted server for people who want the cloud services without going through us."

This record covers the sixth.

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **It sits beside D139,** which says the cloud services "might not be open". A server people run themselves has to be distributed to them. Whether it is open source, or a closed program they are allowed to run, is not decided.
- **Which services.** App sync (D149) is the one named so far. Recovery keys (D120), the verified program (D144), updates and error reporting (D138) are also services of ours; which of them a self-hosted server replaces is not decided. Some cannot sensibly move: OS updates and signing come from us.
- **Every client feature needs a "which server" setting,** and the OS must work fully with our service, with a self-hosted one, and with none.
- **Two implementations of one protocol drift apart** unless ours is the same code people self-host. The simplest way to keep the promise is to run what we ship.
- **Support.** People who self-host need installation, upgrades and data migration that work without us.

## Relation to other decisions

- D139 and D149.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q148](../specs/open-questions.md).
