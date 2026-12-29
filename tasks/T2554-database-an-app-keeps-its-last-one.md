---
id: T2554
title: Database: an app keeps its last one before a change of its shape (D282)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T06:55Z
---

## Goal

Owner, answering T1868 on 2026-12-29: "Yes to both; […] And yes, it's cheap to keep db backups on migration."

Before a new version of an app changes the shape of its database, it keeps the one it had until the next such change (D282). An older version of the app can then offer to go on with it.

It belongs in the framework's database package, so that no app builds it by itself. What the older version shows the person, and that the two are not merged, is in the decision.

The copy shares on disk what is the same, so it takes little room. That is to be measured on our file system, also for a file in write-ahead log mode.

## Done when

- [ ] Before a migration that changes a database's shape, the framework keeps the one it had, and the next such change replaces it
- [ ] A full disk or a power cut during the copy leaves the app with a database that opens, shown by a check
- [ ] An older version that meets a newer database is told that a copy it can read is there
- [ ] Files uses it, with the apps' coordinator
