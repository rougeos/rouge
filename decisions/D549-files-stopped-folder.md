---
id: D549
title: Keep completed files and show the stopped result in the same transfer
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Keep completed files and show the stopped result in the same transfer

When a person stops a folder copy, keep the original and the completed files at the destination. Change the same transfer dialog to show how much finished and offer Show in Files.

**Status** — Decided on 27 December 2026 by the owner in T1170.

## Context

A person can stop a copy after 80 of 100 files have arrived. The folder already has its requested name, so another app may have saved work in it too.

## Options considered

Leave the folder in place and offer to show it, add an action to move the folder to Trash, or ask what to do each time.

## Why

The owner chose to keep completed copies and see the result in the same dialog. Moving the entire folder to Trash could also remove files that were never part of the copy.

## Consequences

Someone who wants to clean up the destination can inspect it first. Files must track which copies finished before the stop took effect, and check the folder’s identity before showing it. A new folder at the old path belongs to a different operation.

## Relationship to earlier decisions

This resolves Q533. [D536](D536-folder-copy-name.md) covers naming the folder during the copy. [D529](D529-files-transfer-requests.md) covers the transfer record. Recovery after an interruption remains separate.

## Specification

See [Copying folders](../specs/16-files-app.md#copying-folders).
