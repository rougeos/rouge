---
id: T408
title: Shared adapter lifecycle for Files, Messages, Calendar, Notes and Music
status: done
owner: app adapters agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:56Z
parent: T405
---

## Goal

Use existing local specs and decisions to identify a common minimum lifecycle and where each domain has to differ. Include cloud storage in Files and preserve open choices on Music.

## Done when

- [x] Report the domain examples and unresolved choices, especially paths and offline support in Files.

## Log

- 2026-12-22T03:51Z started
- 2026-12-22T03:51Z The owner also included Photos. Cover each library’s adapter and preservation of originals.
- 2026-12-22T03:51Z D92 calls for independent Notes and Photos libraries and non-destructive photo edits. D91 covers quick folder listings. Cached names do not imply local file contents.
  - Propose sharing discovery, permissions, status and lifecycle per source. Keep operations and conflict rules specific to each domain. Preserve offline changes and originals separately from disposable caches. Music packaging and cloud path semantics remain open.
- 2026-12-22T03:51Z checked: Report the domain examples and unresolved choices, especially paths and offline support in Files.
- 2026-12-22T03:56Z done

## Result

Spec 19 maps seven apps to sources and operations. Music remains open. Files distinguishes cached listings from offline content and pending edits.
