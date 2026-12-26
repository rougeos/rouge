---
id: T1664
title: Dialog — Keep a second choice visible beside Cancel and the default
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-26T13:17Z
parent: T644
---

## Goal

Files needs three actions in the standard Dialog. Open With offers Open Once, Always Open and Cancel (T644). Changing an extension offers two possible names and a return to editing (T634). Both come from the owner’s requests for two buttons in place of a checkbox.

The current Dialog has Confirm and Cancel. A third button in the body would scroll out of view in a short window with a long list (T860).

## Done when

- [ ] Allow a distinct second action in the fixed action area. Each choice can be disabled independently. A single press runs just that choice, Escape returns to editing or cancels, and Return cannot set a default app unintentionally.
- [ ] Check the three localized labels at the smallest supported sizes with long contents, including focus order. Existing two-button dialogs retain their current behavior.
