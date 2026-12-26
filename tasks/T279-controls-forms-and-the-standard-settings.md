---
id: T279
title: Controls: forms, and the standard settings and about panels
status: queued
owner: unstarted
area: kit
created: 2026-12-21
updated: 2026-12-23T19:35Z
---

## Goal

Owner, 2026-12-21, answering the controls inventory (T177, D201): the form controls a settings app needs, and with them 'standard ways to lay out settings panel, like iOS/macOS have, so that apps can easily have a standard looking settings panel. Same for an about panel.'

The controls (group 1 of kit/docs/proposals/controls-inventory.md), none of them on main yet:
- form layouts and labeled content;
- group box and disclosure group;
- stepper and number field;
- the full alert.

What is being made beside it, and says what the standard panel must hold:
- the Settings design (T372);
- the header with navigation, Settings first (T545).

A group as long as the person's own data (networks, apps, accounts) draws its rows with VirtualList inside the group's look.

## Done when

- [ ] The group's controls in the library, each with its canvas entries, checks and docs, written to the component rules
- [ ] A standard settings panel: the layout an app fills in, shown with a real example in the canvas
- [ ] A standard about panel, the same way
- [ ] Shown to the owner in the canvas before it is called done

## Log

- 2026-12-21T05:22Z Asked for by the Tasks app's rebuild (T296, 2026-12-21), which keeps its own until the library has them: a notice, an inline error line, and a labelled form field.
- 2026-12-23T12:47Z For the groups of a settings page as long as the person's own data (networks, apps, accounts): drawn with VirtualList inside the group's look, not as a Column of rows. The case comes from the Settings design (T372).
- 2026-12-23T19:35Z reworded the goal; it was:
  - Owner, 2026-12-21, answering the controls inventory (T177, D201):
  - the form controls a settings app needs (group 1 of kit/docs/proposals/controls-inventory.md: form layouts, labeled content, group box, disclosure group, stepper, number field, the full alert),
  - and with them 'standard ways to lay out settings panel,
  - like iOS/macOS have,
  - so that apps can easily have a standard looking settings panel.
  - Same for an about panel.'
