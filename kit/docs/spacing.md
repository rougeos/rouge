# Spacing: which space goes where

The owner, 2026-12-24: "we need a set of guidelines on where to use what spacing, so that designing
agents just need to apply the recipes." (T454; drawn in the canvas entry "Spacing: the recipes".)

1. Find the place in the table and write what it says.
2. A place that is not here takes the nearest one that is.
3. Never a new number. The set is 2, 4, 6, 8, 10, 12, 16, 20, 24, 32, and `yarn test` refuses
   another. If no recipe fits, ask in the task: the table grows, not the screen.

A name (`gap-controls`) says which kind of place it is; its value is in `design/theme.css`, so it
changes in one line. All values are in points. What differs by a control's size is in
`packages/components/src/scale.ts`, and the controls apply it themselves.

| The place | Value | Write |
| --- | --- | --- |
| Inside a control, at its sides | 6, 8, 10 by size | the control's `size` |
| A text area, above and below its text | 6 | `TextArea` does it |
| An icon to its label | 6 (4 in a small control; 8 after a picture of 32 pt or more) | `gap-icon` |
| A choice's box or switch to its label | 6 | the control does it |
| Controls that belong together, such as Back and Forward | 4 | `gap-related` |
| Controls side by side | 8 | `gap-controls` |
| A label above its field | 4 | `gap-related` |
| A label beside its field | 8 | `gap-controls` |
| Fields, and the parts of a panel, one under another | 12 | `gap-fields` |
| Groups on a page | 24 | `gap-section` |
| A row: outside its selection, then inside it | 10, then 6 | `mx-row-inset`, `px-row` |
| A list's ends, above its first row and below its last | 4 | `py-1` |
| A bar of controls: every side, and between items | 8 | `p-controls`, `gap-controls` |
| A panel or a card | 12 | `p-panel` |
| A dialog | 20 | `p-dialog` |
| A page, such as Settings | 20 | `p-page` |
| A box of text: at its sides, above and below | 12, 8 | `px-3 py-2` |
| A popup to what opened it | 2 | the popup does it |
| A count, a tag, a key cap, at its sides | 4 | `px-1` |
| A menu: round its rows; at a row's sides; icon to label | 4; the size's (8 in a menu); 8 | the menu does it |
| A select's open list | the select's own sides and corner | the select does it |

A row is as tall as a control of its size: 20, 24 or 28; 40 with two lines, 52 with two lines and
a picture.

A dialog's edge is 20 for now (owner, 2026-12-27: "Let's go for 20pt for dialogs for now. After
some use I'll decide if 16pt is better.").

Kept as the owner settled them before: a table's ends are 8 (T521), a sidebar's top is 0.

The library moves to this table one family at a time (T454). What is not moved yet, and every
space that is off the set on purpose, is listed in
`packages/components/test/spacing.test.mjs`.
