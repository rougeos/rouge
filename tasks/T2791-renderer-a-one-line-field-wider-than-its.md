---
id: T2791
title: Renderer: a one-line field wider than its room keeps its caret in sight when its text ends at the right
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T13:56Z
parent: T497
---

## Goal

Setup's account step gets real password rows that look like the name rows (T497, T2787).

Today the renderer cuts off the start of a right-aligned line that is too long, and the caret goes out of sight. TextInput's row variant works around it by measuring the text, which a password never gives.

Repair it in the renderer, as a commit on our fork, together with the next move of the pin.

## Done when

- [ ] A right-aligned one-line input whose text is wider than its room shows its start at rest and follows its caret while typed in
- [ ] TextInput variant="row" takes a password, and its own measuring of the text is gone
- [ ] Checked on both processors, with a password longer than the row
