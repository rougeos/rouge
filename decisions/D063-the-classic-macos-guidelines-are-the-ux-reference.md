---
id: D63
title: The classic macOS interface guidelines are the user-experience reference
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D151, D257, D264, D275]
specs:
  - specs/13-app-framework.md
---

# D63: The classic macOS interface guidelines are the user-experience reference

The component library and the desktop follow the core of Apple's Human Interface Guidelines for macOS as they stood before the Liquid Glass redesign. Usability comes before visual effect.

**Status:** decided on 2026-12-15 by the owner.

## Context

D49 makes us the vendor of our own style, and D51 asks for a state-of-the-art platform. The design language (D60, D62) fixes how things look; it did not say which body of interaction design decides how controls behave, where they go, and what a window, a menu or a dialog should do. The decision came up while choosing to drop hover effects on controls, as macOS does.

## Options considered

- **Derive behaviour from the reference app alone.** It is a web app and leaves most platform questions unanswered.
- **Follow current platform fashions.**
- **Take the classic macOS guidelines as the reference (chosen).**

## Why

The owner's words: "In general, let's make sure you integrate the core Apple HIG from the glory days (pre-liquid glass macOS), we want great UX, not form over function."

## Costs and accepted consequences

- Component behaviour (menus, dialogs and sheets, focus and keyboard use, default buttons, drag and drop, undo, window behaviour) is specified against that body of guidance, and a departure from it needs a reason.
- The guidelines are a reference for interaction, not for looks: our look is our own (D62).
- They were written for the Mac; where our platform differs (no global menu bar is decided, agents as users, containers), we still have to decide ourselves.

## Refinement, 2026-12-15: first rules taken from the guidelines, and one departure

Decided by the owner after a review of the first components against the guidelines.

- **Tab reaches every control** (owner: "Every control."), not only text fields and lists. This departs from the macOS default, where reaching every control is a setting that is off. The window controls and the accessories inside a field (a clear button) are not stops.
- **Labels of buttons and settings use title case,** as the guidelines ask.
- **Switches and checkboxes are not mixed for the same kind of setting in one list.** A switch is for a change that applies at once; a checkbox belongs to a form that is submitted. This becomes a written rule of the component library.

## Supersedes and superseded by

Builds on D49 and D51. Accompanies D62.

## Where the detail lives

- [kit/design/](../kit/design/README.md)
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8
