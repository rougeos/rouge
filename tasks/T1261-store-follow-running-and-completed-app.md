---
id: T1261
title: Store — Follow running and completed app jobs through Kit
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:49Z
parent: T851
---

## Goal

Use the Kit T1254 app service in the Store controller layer for its first read-only view of real job types. Follow one stream across two readers and across pages. Keep failures and next-launch information attached to the right job.
Use generated or recorded replies through the shared methods. Leave the design, account, installed system and actual update operations alone.

## Done when

- [ ] Exercise an empty first answer, manual and automatic work, an interrupted download restarting lower, missed intermediate steps, shared updates, a finished group with failed apps and a repeated removal without a source. Never infer group membership from timing.
- [ ] Read the new snapshot after a disconnect, retain no obsolete callbacks or live subscriptions after close, and distinguish no jobs from unavailable information. Check Store types and tests with Kit T1254, then report what the command and page integration still needs.

## Log

- 2026-12-24T05:48Z started
- 2026-12-24T05:49Z Kit 58dc1475c exposes appsService.watch, AppJob and AppJobs. I am using a Store OwnSource with useSystemValue to share one read-only Watch until the last reader leaves.
  - The source must replace progress on each answer and discard values on disconnect. The app page will match known app identities without inferring group membership or a missing source. The shared inventory controller stays separate.
