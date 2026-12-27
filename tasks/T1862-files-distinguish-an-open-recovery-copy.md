---
id: T1862
title: Files — Distinguish an open recovery copy from one still waiting
status: in-progress
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:14Z
parent: T1155
---

## Goal

The owner chose in D535 to let an authorized recovery copy finish on its open source after removal or reinstallation. Check where the actual Files transfer code can make that distinction if a second copy has not opened its source yet.

Use generated data and recording operations only. Trace loss of editing rights separately from a changed installation. There is no live app removal service in this trial.

## Done when

- [ ] Follow the actual transfer and source lifetime through a queued request, a pending open, an active copy and a published result. Compare removal and reinstallation under the same ID with a change to edit permission alone.
- [ ] Show where a second copy would need fresh confirmation and where the first must keep its original file. Give a bounded replay or a source trace if a missing service prevents it. Separate the current guarantees from a private proposal and name any concrete dependency.

## Log

- 2026-12-27T00:14Z started
