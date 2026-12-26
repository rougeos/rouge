---
id: D504
title: Return a refused folder request to the calling app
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

# Return a refused folder request to the calling app

When another app asks Files to show a folder outside Home, return an error so that app can explain the refusal. Leave the current Files window unchanged and open no new window.

**Decided on 2026-12-23 by the owner in T594**, resolving Q505.

## Context

An app can offer “Show in Files” for a folder Files cannot display. The first version of Kit answers the caller as soon as it recognizes a directory. Files checks the location afterwards. The caller can therefore report success while nothing opens.

## Options and rationale

The owner selected “Return an error so the requesting app can explain it”. The recommendation in T594 was to keep the explanation next to the action that prompted it.

The other options were a brief notice from Files or keeping the silent behavior. A notice would reach people whose app ignores errors. Silence leaves them guessing whether the action worked.

## Consequences

The launch service needs to know the scope before it answers. The caller should be able to explain the limit without repeating a private path. A caller that ignores the error may still give no feedback.

Kit covers the launch contract in T630. Files adopts it in T632 and keeps its own folder checks. OS verifies the result in the installed image in T631.

## Relationship to earlier decisions

This supersedes no earlier decision and grants no additional access. Which folders [Files](../specs/16-files-app.md) may show remains a separate question in [Q31](../specs/open-questions.md).
