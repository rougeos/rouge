---
id: T999
title: Settings — Read the default and available apps by file or link type
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T19:38Z
parent: T645
---

## Goal

An app can send Settings to apps.defaults for application/pdf or x-scheme-handler/https (D234, T646). In T998 the Settings receiver has that kind but no document path. Kit exposes appsForFile and appsForFiles by path. Creating an example document would misrepresent a link type.

Identify or provide the public read interface for the kinds Settings can list and the available apps and effective choice for one kind. Reuse the shared resolver used by Files. Keep Reset in T575 and the interaction in T645.

## Done when

- [ ] Tell Apps how to distinguish unknown, known with no handler, unreadable preferences and a missing saved app. Preserve explicit, system and single-app origin. Include file, web and mail types and exclude the Settings scheme.
- [ ] Check agreement with Files for a known file type. Reading or following an invitation writes no preference and opens no document. Give Apps the proposed form early.
