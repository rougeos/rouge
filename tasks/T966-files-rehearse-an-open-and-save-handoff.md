---
id: T966
title: Files — Rehearse an Open and Save handoff with Kit
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:32Z
parent: T659
---

## Goal

Use the T935 Kit request types and the T936, T946 and T963 chooser in an isolated trial with a controlled recipient. Keep request metadata outside the chooser fields. Return the opaque choice only to the request that produced it.

Exercise the change from a list of active IDs to the per-window waiting flag in T948. Leave real registration, grants, window input and the policy on changed files out of the trial.

## Done when

- [ ] Confirm ordered multi-file Open and a single new or existing Save with generated data. Preserve filters, folder bytes and exact entry observations. Refuse unsupported modes before presenting a window.
- [ ] Exercise a lost caller, changed choice, late pin, cancellation while preparing the result, two simultaneous requests and teardown. Check the active list and release each abandoned choice without affecting a newer one.
- [ ] Review the smallest proposed handoff with Kit and record any gaps. Do not open a bus, install a service, start a desktop or grant access.

## Log

- 2026-12-23T18:30Z started
- 2026-12-23T18:30Z Using Files 765bb517a and Kit 83b310928 in a disposable tree. Checking where the actual TypeScript request ends and the native stand-in must begin. No bus, GUI or grants.
- 2026-12-23T18:32Z The typed bridge builds against Kit 83b310928 and Files 765bb517a. Testing the exact four advertised modes in T935. The Rust fit step can reduce a several-folder request to one folder if only singular support is advertised. Both folder modes stay off.
  - Using the real windowless startFiles and generated SQLite store, in-memory native callbacks and simulated per-window presentation. No transport or host loaded.
