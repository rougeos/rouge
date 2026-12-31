---
id: D527
title: Confirm a filename extension change in Files
status: refined
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D560]
refines: []
specs:
  - specs/16-files-app.md
---

# Confirm a filename extension change in Files

Files asks before a rename changes a file’s extension. The same confirmation applies when the original extension was hidden in the list.

**Status** — Decided on 2026-12-24 UTC by the owner in T634.

## Context

The owner gave the example of a file named `file.jpg` that appears as `file`. Typing `file.png` looks like adding an extension. The existing file already has one.

## Options

The previous design accepted a valid, available name immediately. The owner requested a confirmation that covers both a visible change and a change to a hidden extension.

## Why

In the owner’s example, the person should see that they are changing `.jpg` to `.png` before the rename takes effect.

## Consequences

An intentional extension change takes one more action. Files needs the full original filename for comparison. A person changing only the part before the extension can still finish inline. This decision leaves the default visibility of extensions open.

## Related decisions

This supersedes no earlier decision. [D560](D560-files-rename-visible-name.md) settles which name appears when editing starts and what happens when someone adds a second extension.

## Specification

See [the Files specification](../specs/16-files-app.md).
