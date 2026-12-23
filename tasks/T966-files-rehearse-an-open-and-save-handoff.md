---
id: T966
title: Files — Rehearse an Open and Save handoff with Kit
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:38Z
parent: T659
---

## Goal

Use the T935 Kit request types and the T936, T946 and T963 chooser in an isolated trial with a controlled recipient. Keep request metadata outside the chooser fields. Return the opaque choice only to the request that produced it.

Exercise the change from a list of active IDs to the per-window waiting flag in T948. Leave real registration, grants, window input and the policy on changed files out of the trial.

## Done when

- [x] Confirm ordered multi-file Open and a single new or existing Save with generated data. Preserve filters, folder bytes and exact entry observations. Refuse unsupported modes before presenting a window.
- [x] Exercise a lost caller, changed choice, late pin, cancellation while preparing the result, two simultaneous requests and teardown. Check the active list and release each abandoned choice without affecting a newer one.
- [x] Review the smallest proposed handoff with Kit and record any gaps. Do not open a bus, install a service, start a desktop or grant access.

## Log

- 2026-12-23T18:30Z started
- 2026-12-23T18:30Z Using Files 765bb517a and Kit 83b310928 in a disposable tree. Checking where the actual TypeScript request ends and the native stand-in must begin. No bus, GUI or grants.
- 2026-12-23T18:32Z The typed bridge builds against Kit 83b310928 and Files 765bb517a. Testing the exact four advertised modes in T935. The Rust fit step can reduce a several-folder request to one folder if only singular support is advertised. Both folder modes stay off.
  - Using the real windowless startFiles and generated SQLite store, in-memory native callbacks and simulated per-window presentation. No transport or host loaded.
- 2026-12-23T18:34Z Linux arm64 replay passed with two simultaneous requests settling in reverse order. Checked non-text folder bytes, ordered names with lookalike labels, a hidden existing Save file, first-Save prompt, missing new name, selected filters and All Files. No opaque choice was released on either success.
  - The first two launcher attempts inherited the scratch Home too early and stalled before tests. Scoped the generated Home to the Linux test process and retried through the shared lock.
- 2026-12-23T18:34Z checked: Confirm ordered multi-file Open and a single new or existing Save with generated data. Preserve filters, folder bytes and exact entry observations. Refuse unsupported modes before presenting a window.
- 2026-12-23T18:35Z Added a real file between a simulated positive pin for a free Save name and the Files folder refresh. Files rejected stale confirmation and Replace, released the attempt once and stayed open. An older positive reply after reselection could not release a newer held choice.
  - All 20 replays on Linux arm64 passed with 15 dialogs, 38 active-list checks and 18 simulated attempts each. Five choices were delivered. Six abandoned attempts called release, including calls that the ended recipient ignores. None remained held. A separate swapped-object control produced attempt zero for both requests.
- 2026-12-23T18:35Z checked: Exercise a lost caller, changed choice, late pin, cancellation while preparing the result, two simultaneous requests and teardown. Check the active list and release each abandoned choice without affecting a newer one.
- 2026-12-23T18:36Z Reproduction and source boundaries are in build/t966/README.md. A fresh strict check and another 20 runs matched the first 20 byte for byte. Two deliberate failures per replay are Files quitting with active requests.
  - Release on the individual attempt. Kit ends the request signal before settling even a good answer. A blanket release on that signal could drop the winning choice. The Kit package converts failed and unavailable to unproven when calling native code, distinct from missing.
  - Apps sent these details to Kit. Real window presentation, failure handling, T929, native handoff and both-target checks remain open.
- 2026-12-23T18:36Z blocked: Waiting for Kit feedback through Apps on the handoff and lifecycle. The isolated replay and its reproduction are complete.
- 2026-12-23T18:36Z unblocked
- 2026-12-23T18:36Z Kit confirmed in #7724 that the normal-end abort in 83b310928 is a defect. Kit will remove it and add a regression check. The Files per-attempt cleanup works with either lifetime. The mapping of failed and unavailable to unproven is intentional.
  - The first 12 runs of the expanded 15-dialog case passed with 38 active-list checks each. They preceded the two batches of 20 with the separate swapped-object check. Apps will track the Kit fix and actual bus checks.
- 2026-12-23T18:36Z checked: Review the smallest proposed handoff with Kit and record any gaps. Do not open a bus, install a service, start a desktop or grant access.
- 2026-12-23T18:36Z blocked: Isolated replay complete. Waiting for Apps review. Kit tracks its normal-end signal fix and real bus checks.
- 2026-12-23T18:38Z done

## Result

I reviewed the Files and Kit handoff and the 52 controlled runs of 15 dialogs. Each delivered five choices and left none held. A new file invalidated a pending Save.

Kit confirmed a separate cancellation on success and is correcting it in T935. The real bus, window and access checks remain open.
