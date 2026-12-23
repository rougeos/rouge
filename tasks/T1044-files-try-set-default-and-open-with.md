---
id: T1044
title: Files — Try Set Default and Open with separate answers for each action
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:08Z
parent: T644
---

## Goal

The T644 sample lets someone change the default and open the document with one press. Try it against the proposed Kit T625 writer with the real Files chooser controller. A saved preference and delivery to an app can succeed or fail independently.

Use an isolated trial with a controlled recipient and generated documents. Keep the choice of behavior on partial failure open. Never change real preferences, send a document to a viewer or change the registered sample.

## Done when

- [ ] Compare Open Once with the explicit change. Track writes and deliveries for a sole viewer, a missing previous default and unreadable preferences. Use exact file bytes. Include double presses and a delayed answer.
- [ ] Try failure, cancellation, uncertain replies and a change of selection during either step. Check that a later answer never opens the new selection, repeats a write or retries an uncertain launch. Keep T925 and T929 distinct.
- [ ] Record which results the current interfaces can preserve, the smallest changes needed and any choice that belongs to the owner. Check with Kit before relying on the proposal.

## Log

- 2026-12-23T21:06Z Kit confirmed the intended sequence in the chooser. Start opening the file first. Send the explicit preference choice separately without waiting for the opening to finish. Preserve each answer, including uncertainty, without an automatic retry. Try both completion orders.
  - The T644 visual round remains open. This trial can use a controlled recipient and the public Kit calls.
- 2026-12-23T21:08Z started: Reading the current chooser and Kit T625 writer. Will try both completion orders with controlled answers and generated names only.
