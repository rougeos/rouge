---
id: D510
title: Preview starts with viewing images and PDFs
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D522]
refines: [D168]
specs:
  - specs/17-first-party-apps.md
---

# Preview starts with viewing images and PDFs

Preview’s first release opens images and PDFs for viewing. Choose editing features later.

**Decided on 2026-12-23 by the owner in T103.**

## Context

Quick Look lets someone inspect a selection in Files. Preview is the standalone viewer that opens the document. Files needs the shared rendering work first.

## Options and rationale

The alternatives included basic image edits such as cropping and rotation, PDF markup and forms, or both. The owner chose the viewing scope.

> Viewing first, choose editing features later

Apps recommended this scope so the first rendering path could serve both Quick Look and Preview while questions about undo, saving and preserving originals remain open. The owner gave no further reason.

## Consequences

The first design covers actual size, zoom, fitting the document to the window and turning PDF pages. A person who needs to change a document will need another editor. There is no commitment to a particular editing feature.

T643 covers the design. T103 remains open until supported images and PDFs open by default on both architectures. An explicit choice of another app takes precedence.

## Relationship to earlier decisions

This refines [D168](D168-quick-look-and-preview.md) and leaves [Quick Look in Files](D508-files-quick-look-and-dialogs.md). See [first-party apps](../specs/17-first-party-apps.md) and [Q163](../specs/open-questions.md) for remaining scope questions.
