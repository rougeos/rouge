---
id: D273
title: A refused value has a red border, and says why in a bubble while the field has the keyboard
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/13-app-framework.md
---

# D273: A refused value has a red border, and says why in a bubble while the field has the keyboard

A field whose value cannot be used has a red border. While it has the keyboard it also has a red ring, and the reason stands right under it in a bubble with a warning sign, over what is below. Every field does this the same way.

**Status:** decided by the owner on 2026-12-28, in task T1900. It is built.

## Context

A wrong value looked different from place to place: a red border inside the yellow ring in a text field, and a reason on a line of its own in a form, which pushed the rest down. The owner first settled the look on a name refused in a table, on 2026-12-27:

> That works. Ship it. And yes, let's use that as the standard component. Same for the tooltip, let's standardize.

## The options

Shown in a form:

1. **As settled in the table:** red border, red ring, the reason in a bubble. The other refused fields keep a red border and a warning sign. The coordinator recommended it.
2. **The reason on a line of its own** that moves the rest down, with the red ring.
3. **Another look.**

## The owner's answer

> No need to keep a little sign when not focused, just open the tooltip when focused.

> Otherwise it's good. Ship it.

## What was decided

- One component of the framework draws it, for a name in a table, a text field, a password field and a text area. An app gives the words and nothing else.
- A refused field without the keyboard has its red border and nothing else.
- A screen reader says the reason with the field.

The lock screen keeps its own line for a wrong password.

## Why

The owner asked for one standard component. No reason was given for dropping the sign in the fields without the keyboard.

## What it costs

- The bubble covers the label of the next field, and part of that field when the reason has two lines.
- In a form with several refused fields, only the reason of the one with the keyboard can be read. A person goes to a field to learn what is wrong with it.
- Nothing picks the first refused field by itself yet: the app gives it the keyboard.

## Links

- [13-app-framework.md](../specs/13-app-framework.md), section 8
