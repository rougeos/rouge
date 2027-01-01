---
id: D516
title: Keep discarded items private from apps with general Home access
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D415, D577]
refines: []
specs:
  - specs/16-files-app.md
---

# D516 — Keep discarded items private from apps with general Home access

A sandboxed app’s general access to Home must exclude the contents of Trash, including records of the original locations.

**Status** — Decided on 2026-12-23 by the owner in T723.

## Context

The Home volume can hold discarded files alongside the records Files needs to put them back. An app with access to the whole volume could otherwise read both.

## Options and rationale

The owner chose “Keep Trash private from sandboxed apps with general Home access” over letting those apps browse Trash. The trial in T724 showed that a sandbox rule could keep Trash private while allowing fast moves on the same volume.

## Consequences

Trash stands beside the person’s files, outside the folder that sandboxed apps receive through a Home grant (T783). This avoids covering a directory inside Home, where writes in the T724 trial could appear to succeed and then disappear. Programs outside the sandbox still have the access their account allows.

This resolves Q515 and supersedes no earlier decision. Which files an app may send to Trash was open then (Q179) and is answered by [D451](D451-the-list-of-what-a-sandboxed-app-may-reach.md). The owner has made no choice here about permanent deletion or automatic cleanup.

## Specification

See [Trash and restore in Files](../specs/16-files-app.md#trash-and-restore-under-review).
