---
id: D259
title: An app's database is its own, and the app may change it as it needs
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D282]
refines: [D41]
specs:
  - specs/10-reactive-data.md
---

# D259: An app's database is its own, and the app may change it as it needs

No other app and no service opens an app's database. Whoever needs something from it asks through an interface. A new version of the app may change the database in a way that the version before cannot read.

**Status:** decided by the owner on 2026-12-27, in task T1868. Files works this way today.

## Context

Mail, Notes, Photos and other apps will each have data that others would like to use. It had to be settled whether they read it directly.

## The options

1. **Each database belongs to one app** (chosen). The app can change its tables without breaking anyone, and the sandbox stays closed.
2. **Shared databases that several apps read.** Quicker to build, but each change of a table has to be made in every app at once.

The proposal came with a rule: a version of an app can always open what the next version wrote. The reason given was that the computer may return to an earlier version by itself.

## The owner's answer

> Yes, but why the constraint that it needs to be back compatable. New versions of apps will apply migrations that will probably NOT be back compatible.

## Why the rule fell

Its reason did not hold. The computer returns to an earlier version by itself only while nobody has signed in on the new one ([D416](D416-a-version-that-does-not-start-is-left.md)). Until someone signs in, no app has run and no database has changed.

## What it costs, and what follows

- **An older version can meet a newer database** when a person goes back by choice, when a newer copy of the app is removed again, or when a backup is restored. It then opens nothing and changes nothing, and says so, as [spec 10](../specs/10-reactive-data.md) asks.
- **What one app needs from another needs an interface.** That is more work than reading a table.

## Settled since

- An app keeps its last database before such a change, so that a person who goes back still finds their notes ([D282](D282-an-app-keeps-its-last-database-before-a-change.md), 2026-12-29).

## Links

- [Spec 10](../specs/10-reactive-data.md): changes of a database, and how they are checked
- [D513](D513-app-data-cache-and-temporary-folders.md): an app's folders
- [D185](D185-after-going-back-the-version-left-is-set-aside.md): going back by choice
