---
id: T2419
title: Files — Explain a refused name in New Folder and Save As
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T15:23Z
parent: T659
---

## Goal

Use the shared field error approved in T1900 for the name in New Folder (T634) and in both forms of Save As (T659).

A field explains why a name cannot be used. A folder that cannot be opened or a disk that did not answer needs a separate message that remains visible when focus moves.

Keep the existing rules for valid names, overwriting files and access. Leave the access review in T659 iteration 8 untouched and keep production dialogs off.

## Done when

- [ ] New Folder and both Save layouts show one explanation at the name field without moving other controls. Submitting an invalid name focuses the field. Editing clears the explanation.
- [ ] Check Return and pointer submission, folder navigation, conflicts and replacement. Invalid input never creates a folder or hands over a destination. A disk or service failure still has its own notice.
- [ ] Review the running dialogs and the accessibility tree. Check both Linux architectures with Kit and keep the access design and production switch separate.

## Log

- 2026-12-28T15:23Z started
- 2026-12-28T15:23Z The shared field is on main. Checking name validation separately from request failures in the approved dialogs. Use kit/t2419-files-fields for this change.
