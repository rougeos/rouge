---
id: D545
title: Start by refusing writes at the top of a temporary Home
status: superseded
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: [D448]
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Start by refusing writes at the top of a temporary Home

Start with the top of a sandboxed app’s temporary Home read-only. Preserve the existing writable folders and the limits on access to the person’s files.

**Status** — Superseded on 27 December 2026 by [D448](D448-every-app-has-a-home-of-its-own.md), after the study and before it was built. Decided as a starting point the same day by the owner in T1082. The owner requested a compatibility study before settling what to ship.

## Context

An app can draw its own Save dialog and never call the desktop. In an arm64 trial, gedit, KWrite and LibreOffice reported a successful save in the temporary Home. Even closing normally lost the document. Files never saw the request.

## Options considered

- Refuse writes there. All three editors showed an error and kept the text available to save elsewhere.
- Give each app a private Home on disk. The documents survived. Removing the app together with its data could then erase them.

## Why

The owner prefers the stricter starting point and wants to know how many apps it breaks. Apps that write settings directly under Home could justify a private folder from the outset. The owner wants those files kept out of the person’s real Home either way.

## Consequences

GIMP failed to start in the refusal trial. A successful launch alone also leaves open whether a feature works and its settings survive a restart. Compare both approaches on those outcomes and on saving a document. A declared folder permission by itself cannot answer these questions.

## Relationship to earlier decisions

This leaves [D521](D521-file-dialog-portal.md) in place for apps using the system dialog. Q529 tracks whether compatibility warrants changing the starting point. No earlier decision is superseded.

## Specifications

See [Files and native dialogs](../specs/16-files-app.md#quick-look-and-native-file-dialogs) and [Q529](../specs/open-questions.md).
