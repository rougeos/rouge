---
id: T1044
title: Files — Try Set Default and Open with separate answers for each action
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:13Z
parent: T644
---

## Goal

The T644 sample lets someone change the default and open the document with one press. Try it against the proposed Kit T625 writer with the real Files chooser controller. A saved preference and delivery to an app can succeed or fail independently.

Use an isolated trial with a controlled recipient and generated documents. Keep the choice of behavior on partial failure open. Never change real preferences, send a document to a viewer or change the registered sample.

## Done when

- [x] Compare Open Once with the explicit change. Track writes and deliveries for a sole viewer, a missing previous default and unreadable preferences. Use exact file bytes. Include double presses and a delayed answer.
- [x] Try failure, cancellation, uncertain replies and a change of selection during either step. Check that a later answer never opens the new selection, repeats a write or retries an uncertain launch. Keep T925 and T929 distinct.
- [x] Record which results the current interfaces can preserve, the smallest changes needed and any choice that belongs to the owner. Check with Kit before relying on the proposal.

## Log

- 2026-12-23T21:06Z Kit confirmed the intended sequence in the chooser. Start opening the file first. Send the explicit preference choice separately without waiting for the opening to finish. Preserve each answer, including uncertainty, without an automatic retry. Try both completion orders.
  - The T644 visual round remains open. This trial can use a controlled recipient and the public Kit calls.
- 2026-12-23T21:08Z started: Reading the current chooser and Kit T625 writer. Will try both completion orders with controlled answers and generated names only.
- 2026-12-23T21:10Z Current useOpenItem on T625 6a43907ff passed eight Open Once checks. Both entry routes kept exact bytes and submitted one Open with no preference write.
  - A trial that called saveDefaultApp alongside openWith in the caller sent two writes for one Open on a double press. After changing selection a stale chooser sent a write with no Open. Both accepted and ignored openWith calls resolve to undefined.
  - Testing both calls within one admission check. The proposal starts Open first and submits the write before either reply.
- 2026-12-23T21:11Z The guarded experiment passed the first 38 cases and focused typecheck. A single explicit press issued Open first and a write immediately after. Both reply orders kept their separate states. Open Once kept zero writes.
  - A sole or system viewer can be saved explicitly. Missing previous defaults require a choice. An unreadable chooser refused the explicit action and allowed opening once. A later write error also left the delivery answer intact.
- 2026-12-23T21:11Z checked: Compare Open Once with the explicit change. Track writes and deliveries for a sole viewer, a missing previous default and unreadable preferences. Use exact file bytes. Include double presses and a delayed answer.
- 2026-12-23T21:12Z Replay in build/t1044 passed focused types, 10 current observations and 61 guarded checks on Linux arm64. The controlled host received exact bytes and recorded both result orders. Cancel kept the Kit answer and left the write alone. Neither an uncertain delivery nor a timed out write caused a retry.
  - Fresh lookup saw a different default after timeout. Selection and row changes retired both answers while the original Open survived as in T925. T929 still governs replacement at first grant.
  - Keep both calls in the chooser guard. Preserve each answer for the current request. T644 retains the owner’s choice of feedback on partial failure or cancellation. No native viewer, real preferences or installed handoff.
- 2026-12-23T21:12Z checked: Try failure, cancellation, uncertain replies and a change of selection during either step. Check that a later answer never opens the new selection, repeats a write or retries an uncertain launch. Keep T925 and T929 distinct.
- 2026-12-23T21:12Z checked: Record which results the current interfaces can preserve, the smallest changes needed and any choice that belongs to the owner. Check with Kit before relying on the proposal.
- 2026-12-23T21:12Z blocked: Replay ready for Apps review. T1050 covers the nonvisual implementation.
- 2026-12-23T21:13Z done

## Result

Checked both logs and replay inputs. Eight Open Once cases wrote nothing. Saving separately from the view duplicated one write and allowed one after the choice expired.

All 61 checks of the guarded action passed on Linux arm64 with a controlled host. T1050 implements that action. T644 retains the design review. No installed viewer or real preferences were used.
