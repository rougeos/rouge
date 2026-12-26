---
id: D537
title: Add word processing, spreadsheets and presentations to the first-party apps
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D92]
specs:
  - specs/17-first-party-apps.md
  - specs/apps-plan.md
---

# Add word processing, spreadsheets and presentations to the first-party apps

Plan a word processor, a spreadsheet editor and a presentation app. DOCX, XLSX and PPTX are candidate file formats.

**Status** — Decided on 26 December 2026 by the owner in T1635.

## Context

The original app list includes Notes and a document viewer. The owner also wants to create and edit formatted documents, workbooks and slide decks.

## Options considered

The owner named iWork as the reference for the suite and suggested using DOCX, XLSX and PPTX. Whether those formats are the defaults or supported through import and export remains open.

## Why

The owner requested this addition to the app list. No preference for a particular implementation was stated.

## Consequences

The plan now includes three editors. Before choosing formats, we need to know what happens to existing content when a person edits a file and saves it. The decision sets no release date or feature parity target.

## Relationship to earlier decisions

This extends [D92](D092-the-starting-set-of-first-party-apps.md) and supersedes no decision. Q536 tracks the format choice.

## Specifications

See [Productivity suite](../specs/17-first-party-apps.md#productivity-suite) and [Later work](../specs/apps-plan.md#later-work).
