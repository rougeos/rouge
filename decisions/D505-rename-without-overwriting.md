---
id: D505
title: A Kit operation for renaming without overwriting
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# A Kit operation for renaming without overwriting

Kit will expose a small operation that renames one entry in a directory only if the destination name is free. The check and the rename must be atomic.

**Decided on 2026-12-23 by the owner in T638**, resolving Q508.

## Context

A person renaming a document in Files should never overwrite another document by mistake. JavaScript’s rename operation can replace an existing entry. Checking for a conflict first leaves time for another app to create a file with that name.

## Options and rationale

The owner chose “Add a small reusable operation to Kit”. The recommendation in T638 was to let Files and future save dialogs share the operation within the calling app’s permissions.

A Files-only native helper would need separate packaging. Deferring rename would let folder creation ship first but leave Files without a way to change a name.

## Consequences

Kit owns the native implementation and the errors it reports. Files supplies the open directory and individual names and handles a conflict without changing the other entry.

On Linux the OS team confirmed that `renameat2` with `RENAME_NOREPLACE` works in an account’s Home for files, folders and byte names. If a filesystem cannot provide the guarantee, report that limitation. A second operation that can overwrite the destination would break the guarantee.

## Relationship to earlier decisions

This supersedes no previous decision. [Files](../specs/16-files-app.md) tracks the integration in T635 and Kit tracks the operation in T641.
