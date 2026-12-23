---
id: T969
title: Notes — Keep a rejected edit recoverable when another reader changes the selection
status: queued
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:38Z
parent: T496
---

## Goal

Use a generated library and the existing Notes controller to see what happens when a write fails and another reader edits or selects a different note before Retry. Include rapid inputs and reopening after a successful recovery.

Separate the limits of in-memory recovery from the behavior of saved edits. Keep the design review on T496 undisturbed.

## Done when

- [ ] Check two readers sharing a library, same-ID notes in different libraries, a failed write and a concurrent change before Retry. Track the saved selection and both versions of the text.
- [ ] Check rapid edits, repeated Retry and failure during recovery. Reopen the test library and report exactly which text was durable.
- [ ] Give a small reproducible case for each failure and identify the smallest correction. Leave the preview and real data untouched.
