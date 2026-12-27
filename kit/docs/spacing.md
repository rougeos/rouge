# Spacing: which space goes where

**In review** (T454). The scale is decided. The owner agreed on 2026-12-27 to a control's sides (a
field, a segmented control), a row, a panel, and a dialog at 20 for now. A text area, a menu and a
table's cells are still being looked at. No component has changed yet.

The owner, 2026-12-24: "we need a set of guidelines on where to use what spacing, so that designing
agents just need to apply the recipes."

## How to use it

1. Find the place in the table. Take its value.
2. A place that is not here takes the nearest one that is.
3. Never a new number. If no recipe fits, ask in the task: the table grows, not the screen.

All values are in points. The same table, drawn, is the canvas entry "Spacing: the recipes".

## The recipes

| The place | Value | Write | Why |
| --- | --- | --- | --- |
| Inside a control, at its sides | 6, 8, 10 | the control's `size` | Small, regular, large. The control's height does its top and bottom. |
| A text area, above and below its text | 6 | the component's own | Three lines are as tall as two controls 12 apart. 4, a field's, is the other answer in the review. |
| An icon to its label | 6 | `gap-1.5` | Close enough to read as one thing. |
| Controls that belong together | 4 | `gap-1` | Half the space to the others: Back and Forward. |
| Controls side by side | 8 | `gap-2` | macOS's space between two controls. |
| A label to its field | 4 above it, 8 beside it | `gap-1`, `gap-2` | Above, they belong together; beside, they are two things in a row. |
| Fields, and the parts of a panel, one under another | 12 | `gap-3` | More than a label to its field, so each pair stays a pair. |
| Groups on a page | 24 | `gap-6` | Twice the space inside a group, so a page reads as blocks. |
| A row: outside its selection, then inside it | 10, then 6 | `mx-2.5`, `px-1.5` | Every icon starts at 16 and every name after an icon at 38, in a sidebar, a list and a table. |
| A list's ends, above its first row and below its last | 4 | `py-1` | The first row does not touch the edge. |
| A bar of controls | 8 | `p-2`, `gap-2` | The same on every side and between its items. |
| A panel or a card | 12 | `p-3` | A popover, a card, a floating panel. The same on every side. |
| A dialog | 20 | `p-5` | As a page, for now: the owner decides after some use whether 16 is better. |
| A page | 20 | `p-5` | A window's whole width, such as Settings: macOS's space from its edge. |
| A box of text | 12 at its sides, 8 above and below | `px-3 py-2` | A line of text brings room of its own above and below. |
| A popup to what opened it | 2 | the popup's own | A menu, a popover, a tooltip: near enough to show where it came from. |
| A count, a tag, a key cap, at its sides | 4 | `px-1` | 16 pt tall, and 8 after the text before it. |
| A menu | 4 around its rows, 10 inside them, 8 after an icon | the menu's own | 8 is being tried; it was 9 (T337). |
| A select's open list | 4 around its rows; inside them the select's own 6, 8 or 10 | the select's own | The chosen row has the select's shape, corner included. |

## Where a place has two values

- **An icon to its label** is 4 in a small control, and 8 after a picture of 32 pt or more.
- **A choice** (a checkbox, a radio button, a switch) is the icon of its label: 6.
- **A row is as tall as a control** of its size: 20, 24 or 28. With two lines it is 40; with two
  lines and a picture, 52.

## Settled exceptions

These were settled by the owner, and stay whatever the table says:

- a table's ends are 8 (T521), and a sidebar's top is 0;
- a menu's 10 at its rows' sides (T337), and 8 after an icon if the owner keeps it, where the recipe
  would give 6.

## Parts still in their own round

They take the recipe, and are not drawn in the review:

- **Header navigation (T545)** is a bar of controls: 8 on every side and between its items.
- **A split view (T822):** each pane is a page or a list, with that recipe. The divider takes no
  room of its own.
- **An empty state (T951):** its parts are 12 apart, and it stays 20 from its pane's edge.

## After the yes

Each place gets a name in the theme (`gap-controls`, `p-panel`), so that a value changes in one
line, and a check refuses a space that is neither a name nor a step of the scale (2, 4, 6, 8, 10, 12,
16, 20, 24, 32). The proposed names are in [proposals/spacing.md](proposals/spacing.md), section 5.
