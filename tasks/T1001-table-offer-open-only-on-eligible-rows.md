---
id: T1001
title: Table — Offer Open only on eligible rows and respect an active edit
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T19:44Z
parent: T947
---

## Goal

T997 found that Table offers Open to every enabled row if onOpen is set. In Browse Home a document can be selected but only folders can be opened. During inline rename a press checks isEditing, while the accessible Open calls selection and onOpen without that guard.

Check the shared control and give Files a supported way to expose Open only where it works. Keep ordinary selection separate. A folder, a selectable document with no action and a draft rename are sufficient to reproduce.

## Done when

- [ ] Exercise an accessible Open during an edit and on a selectable row without an action. Keep the draft and selection intact when the action is unavailable.
- [ ] Provide a shared supported pattern for rows with different actions. Confirm eligible folders still open once and let Apps know how T634, T644 and T943 should use it.
