# Review of the base controls' spaces (T454)

A proposal, written 2026-12-24. No component has changed: today and proposed are drawn side by side
in the canvas, on still copies.

The owner, 2026-12-24: "let's start a review of all base controls to see where we can tighten and
make more consistent use of padding/margin/spacing. Make me a proposal with side by side
comparison."

The question asked of each control: does it follow the recipes in [spacing.md](../spacing.md)?

## In short

- **Most controls already do.** Buttons, icon buttons, groups, selects, checkboxes, radio buttons,
  switches, sliders, tooltips and key caps do not change.
- **The most visible fault is in rows.** An icon starts 16 pt from the edge in a sidebar, 19 in a
  list and 21 in a table. Proposed: 16 in all three, with names at 38.
- **Everything gets tighter or stays, but three.** A dialog with a short form is 10 pt taller, of
  which 8 are between its fields; the list and the code view's note grow by 2 and 4 pt.
- **No control gets shorter than its height** in `scale.ts`. The narrowest target that shrinks is a
  toolbar's icon segment, from 36 to 32 pt wide, still 28 tall.

## What changes

| Control | Today | Proposed | Height | Width |
| --- | --- | --- | --- | --- |
| Text field | text 1 pt further in than a button's or a select's | the same line as theirs | same | same, 2 pt more for text |
| Text area | first line 7 from the top | where a one-line field has it: 4 | −6 (small −9, large −3) | same, 2 pt more for text |
| Segmented control | label 10 from its segment's edge | 8, as a button's | same | −4 a segment |
| List | icon at 19, 3 pt from its label; ends 3 | icon at 16, 6 from its label; ends 4 | +2 | same; names do not move |
| Sidebar | count 7 from the selection's end | 6, as the icon at the start | same | same |
| Table | title at 18, icon at 21, name at 44; columns' texts 16 apart | 16, 16, 38; 12 apart | same | names get 6 pt more |
| Toolbar | items 10 apart | 8, as its edges | same | −2 a space |
| Bar with no window controls | 12 at its start, 8 at its end | 8 and 8 | same | −4 |
| Popover | 4 from its button | 2, as a menu and a tooltip | same | same |
| Quick Look's header | 10 around its buttons | 8, as a toolbar | −4 | same |
| Code view | Copy 6 from the end; tag 18 tall with 6 at its sides; note 6 above and below; code 20 from its numbers | 8; 16 tall with 4; 8; 12 | +4 with a note | tag −4; code 8 pt nearer |
| Dialog | 14 at its top, 16 elsewhere; fields 8 apart | 16 on every side; fields 12 apart | +10 for a short form, +2 with no fields | same |

## Questions for the owner

1. **A dialog's edge: 16 or 20?** The pick is 16: it is the tighter answer, and nearly today's. 20
   is drawn beside it. It is macOS's space from a window's edge and the value a page has, and it
   makes the same form 22 pt taller instead of 10.
2. **A menu's icon to its label: 9 or 6?** The pick is to keep 9, as settled in T337. 6 is what
   every other row would have.

## In the canvas

Branch `kit/t454-spacing`, group Foundations/Spacing:

- "Spacing: the recipes": the table of `spacing.md`, each place drawn with its space;
- "Spacing review: …", one entry a family: buttons and fields, choices, menus and lists, tables,
  panels and dialogs, toolbars, feedback.

Each review entry has a switch, off at first, that draws the spaces with their numbers: orange for
one that changes, blue for one that stays.

## Not drawn

- **A table's pictures in rows (T642) and its rejected name (T887)** have rounds open. For T887: a
  cell's side goes from 8 to 6, and the edit field reaches 5 pt past its text, so it still fits.
- **Header navigation (T545), split view (T822) and empty state (T951)** are not on `main` yet. They
  have a recipe, and no drawing here.
- **Apps' own screens.** They follow once the controls do.

## How far the copies can be trusted

- The field, text area, segmented control, sidebar, list, table, toolbar and code view were compared
  with the library's own, on the Mac's off-screen render: no pixel differs, light and dark, at
  scales 1 and 2. The two pages are the hidden entries "Spacing check: …".
- The dialog, popover, Quick Look header, menu, tooltip and plain bar have the library's measures,
  but were not compared pixel by pixel.
- Nothing was rendered on Linux, and no workflow has run.
