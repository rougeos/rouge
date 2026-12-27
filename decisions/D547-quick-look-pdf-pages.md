---
id: D547
title: Read every page of a PDF in Files Quick Look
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

# Read every page of a PDF in Files Quick Look

Let a person read any page of a PDF directly in Files Quick Look. Show the first page as soon as it is ready and load further pages on demand.

**Status** — Decided on 27 December 2026 by the owner in T1062.

## Context

A person comparing documents with similar covers may need a later page to recognize the right one. A trial with the shared document reader delivered the first page for 128 generated selections, before drawing.

## Options considered

Start with pictures alone, show the first PDF page with its page count and open a viewer for the rest, or let the person read every page in Quick Look.

## Why

After comparing the options with the behavior on macOS, the owner chose access to all pages in the first version.

## Consequences

Keep Left and Right available for switching files. Page requests need cancellation and a memory limit. A reply for a previous file must never enter the current document. The paging controls and thumbnail treatment still need design review.

## Relationship to earlier decisions

This settles PDF scope within Q163. [D508](D508-files-quick-look-and-dialogs.md) places Quick Look in Files. [D510](D510-preview-starts-with-viewing.md) covers the standalone viewer. Neither is superseded.

## Specification

See [Quick Look in Files](../specs/16-files-app.md#next-interactions-under-review).
