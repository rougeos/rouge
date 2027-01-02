---
id: D282
title: An app keeps its last database before it changes its shape
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D259]
specs:
  - specs/10-reactive-data.md
---

# D282: An app keeps its last database before it changes its shape

Before a new version of an app changes the shape of its database, it keeps the one it had. The copy stays until the next such change. An older version of the app can then offer to go on with it.

**Status:** decided by the owner on 2026-12-29, in task T1868. It answers what [D259](D259-an-apps-database-is-its-own.md) had left open. Not built.

## Context

An app may change its database in a way that the version before cannot read (D259). The older version then opens nothing and says so. A person meets this when they go back to the system they had before, when a newer copy of the app is removed, or when a backup is restored.

## The options

1. **Keep the last database until the next change** (chosen).
2. **Keep none.** The older app says that it cannot open the data, and the person updates it again.

## The owner's answer

> Yes to both; […] And yes, it's cheap to keep db backups on migration.

## Why this one

The two databases share on disk what is the same in them, so the copy takes little room. Without it, a person who goes back has no notes, no mail and no drafts until they go forward again.

## What it costs, and what follows

- **What was done since the change is not in the copy.** It stays in the newer database, and the older app has to say so before it goes on with the copy.
- **Two databases can then differ.** They are not merged. The person chooses which one they work in.
- **One copy, not a history.** The next change replaces it. Backups are for what is older.
- **The copy is for incompatible changes.** An addition that works in both directions, with the version unchanged, makes none and replaces none (clarified by the lead coordinator, 2026-12-31, [T2919](../kit/docs/proposals/databases-going-back.md)).

## Links

- [D259](D259-an-apps-database-is-its-own.md): an app's database is its own
- [Spec 10](../specs/10-reactive-data.md): changes of a database, and how they are checked
