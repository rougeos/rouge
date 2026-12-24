---
id: T1337
title: Store — Start one Update All request and follow its own result across readers
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:20Z
parent: T851
---

## Goal

Use T1332 to add the nonvisual Updates action to the Store controllers. One owner serves the Store’s readers. Keep the current page, individual jobs, fresh inventory and the automatic update preference independent. Use only Kit’s existing calls.

Start only on an explicit press when no group is active. Follow existing automatic work passively until the separate product choice. Preserve individual failures when the overall job is done. Do not infer missing job membership or repeat a write after losing its reply.

## Done when

- [ ] Exercise duplicate and stale actions across two readers, late or missing receipts, disconnect before the first Watch, expiry, failure, a background update and an unrelated app. No repeated submission or cancellation of a different job. Preserve visible app failures.
- [ ] Cover fresh inventory after completion without a refresh loop, and departure of a reader. Run types, controller structure and Store checks with generated answers. Supply the reviewed patch and replay. Keep the design and installed service trials separate.
- [ ] Review and verify the combined Linux runs with Kit and compare the landed code.

## Log

- 2026-12-24T08:20Z started
