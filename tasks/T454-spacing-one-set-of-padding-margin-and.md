---
id: T454
title: Spacing: one set of padding, margin and gap values and rules for the library and the apps
status: in-progress
owner: spacing agent
area: kit
created: 2026-12-22
updated: 2026-12-22T08:14Z
---

## Goal

The owner, 2026-12-22, in the notifications round's thread (T203), for the coordinator:

"I think we should start work on standardizing the padding/margin options used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the place right now."

So: one set of spacing values and named rules for the whole library and the apps built on it, in place of values chosen component by component.

Stage 1 is an audit and a proposal, not a change: which padding, margin and gap values are used today, where, and where the same kind of place uses different values; then a proposed scale and the rules that say which step a kind of place takes (a control's inset by size, a panel's padding, a list row, the gap between controls, between a label and its field, between sections, a window's edge).

Stage 2 applies it, after the owner has chosen, as a design round for what changes visibly.

## Done when

- [ ] An inventory, measured from the code: each spacing value in use, how many times, in which components, and the places of one kind that disagree.
- [ ] A proposal in kit/docs/proposals/: the scale, the named rules, what each component would change by, and a canvas entry that compares today's and the proposed spacing on real screens; the owner's choice asked in the task.
- [ ] After the owner's answer: the scale and rules in the tokens and in kit/docs/component-style.md, components and apps moved to them, a check that refuses a value outside the scale; pictures read; an entry in kit/docs/changes.md. Checked by the coordinator and on main.

## Log

- 2026-12-22T08:14Z started: Started stage 1 only: the audit and the proposal, on branch kit/t454-spacing in its own worktree. No component changes.
