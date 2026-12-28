---
id: D536
title: Give a copied folder its requested name from the start
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Give a copied folder its requested name from the start

Create the destination folder under its requested name when copying begins. Track whether it is complete separately.

**Status** — Decided on 26 December 2026 by the owner in T1163.

## Context

A folder can contain thousands of files. Its name can appear in other windows and apps long before the last file arrives.

## Options considered

Use a temporary name until a final rename, or use the requested name throughout and show progress in Files.

## Why

The owner chose the requested name and found the temporary name unfamiliar. They suggested trying a slightly dimmed folder while it is incomplete.

## Consequences

Another app can find the path before copying finishes. It can also add files there. Completion therefore needs a record for the folder, including empty folders. The visual treatment and what to offer after Stop remain under review.

## Relationship to earlier decisions

This resolves Q532 and supersedes no decision. [D529](D529-files-transfer-requests.md) describes the transfer record.

## Specifications

See [Copying folders](../specs/16-files-app.md#copying-folders).
