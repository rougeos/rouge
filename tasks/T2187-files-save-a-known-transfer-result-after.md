---
id: T2187
title: Files — Save a known transfer result after a temporary database lock
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:14Z
parent: T1207
---

## Goal

In T2177 a competing writer kept a finished transfer from recording its answer. The queue still knew what had happened. Before moving window state, try saving that observed answer once the writer releases the database. Never invoke a file operation again.

Use the private queue exercise and generated databases. Separate a temporary lock from a different request, a terminal answer already recorded, a newer database, a restored claim with no live result and a persistent refusal. Leave shutdown policy and the installed check open.

## Done when

- [ ] Compare the current queue and a bounded attempt to record an observed answer before closing the original owner. Check what Quit sees and what survives two reopens. Count recorded starts and writes separately.
- [ ] Prove that an old result cannot overwrite a different request or a committed answer. A restored claim alone starts nothing. Supply a runnable comparison and describe where the available identities or replies fall short.

## Log

- 2026-12-27T20:14Z started
