---
id: T2787
title: TextInput — Edit a value directly in a settings row
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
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
- 2026-12-30T11:51Z Kit design: TextInput variant="row" is on kit/t2787-row-field (5f542bb492): no box, fill or ring; text and hint end where a row value ends; long values rest at their start with a fade. Pictures made off screen. A trial of clicking, dragging and typing is running on a hosted runner.
- 2026-12-30T13:52Z Interaction trial on a hosted runner (runs 52744070129, 52744745500), at 5f542bb492:
  - typing, clicking left of the text, clicking at its end, dragging over it, a long value with Home and End, and the error bubble behaved as meant;
  - the first Tab into a field not yet focused selects the whole value.
  - No new native module: the patch changes no Rust. Not for password rows yet.
- 2026-12-30T13:52Z Read by the coordinator at 5f542bb492, with its pictures: no border, no fill, text and placeholder at the row's end. Given to Apps for the Setup preview (T497).
  - Left after the owner's word: checks, component pages, the change note.
  - Not for passwords yet: a long right-aligned secret would hide its caret.
- 2026-12-30T15:41Z assigned: kit-coordinator
- 2026-12-30T15:41Z Finished and accepted; joined into the branch of the desktop's 82nd build (771f99a111). Nobody works on it now: it waits for that build's full run.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
