---
id: T2787
title: TextInput — Edit a value directly in a settings row
status: in-progress
owner: Kit design agent (row field)
area: kit
created: 2026-12-30
updated: 2026-12-30T11:33Z
parent: T497
---

## Goal

In setup’s first account step, Full name and Account name need to look like editable values on the right end of the row. TextInput variant="light" still draws a box. The empty field has no hint.

The owner on T497, December 30, 2026 UTC

“I asked for a fully borderless/bacgroundless input that could have right aligned text and a placeholder for typing inside a settings row.”

The smallest example is a SectionRow labeled Full name with a regular TextInput, placeholder and testID setup-full-name. The full preview lives on kit/t497-round5 at d59c1d59f9.

## Done when

- [ ] Share a supported input in SectionRow that shows a right-aligned value or placeholder, with no field border or fill. Show how an empty field receives focus and retains the caret and selection while typing.
- [ ] Verify short and overflowing text, a selected value, a placeholder, focus and disabled contrast. Send Apps the preview revision and any required native module. Keep default and light inputs unchanged.

## Log

- 2026-12-30T11:33Z assigned: Kit design agent (row field)
- 2026-12-30T11:33Z started
