# Review of the base controls' spaces (T454)

A proposal, written 2026-12-24. No component has changed: today and proposed are drawn side by side
in the canvas, on still copies.

The owner, 2026-12-24: "let's start a review of all base controls to see where we can tighten and
make more consistent use of padding/margin/spacing. Make me a proposal with side by side
comparison."

The owner answered the first version on 2026-12-27; what they agreed to is marked so below, and the
canvas says "Agreed" over it.

The question asked of each control: does it follow the recipes in [spacing.md](../spacing.md)?

## In short

- **Most controls already do.** Buttons, icon buttons, groups, selects, checkboxes, radio buttons,
  switches, sliders, tooltips and key caps do not change.
- **The most visible fault is in rows.** An icon starts 16 pt from the edge in a sidebar, 19 in a
  list and 18 in a table. Proposed: 16 in all three, with names at 38.
- **Everything gets tighter or stays, but three.** A dialog with a short form is 22 pt taller, of
  which 8 are between its fields; the list and the code view's note grow by 2 and 4 pt.
- **No control gets shorter than its height** in `scale.ts`. The narrowest target that shrinks is a
  toolbar's icon segment, from 36 to 32 pt wide, still 28 tall.

## What changes

| Control | Today | Proposed | Height | Width |
| --- | --- | --- | --- | --- |
| Text field | text 1 pt further in than a button's or a select's | agreed: the same line as theirs | same | same, 2 pt more for text |
| Text area | first line 7 from the top | 6, or a one-line field's 4 | −2, or −6 | same, 2 pt more for text |
| Segmented control | label 10 from its segment's edge | agreed: 8, as a button's | same | −4 a segment |
| List | icon at 19, 3 pt from its label; ends 3 | agreed: icon at 16, 6 from its label; ends 4 | +2 | same; names do not move |
| Sidebar | count 7 from the selection's end | agreed: 6, as the icon at the start | same | same |
| Table | title at 18, icon at 18, name at 42; columns' texts 16 apart | 16, 16, 38; 12 apart | same | names get 6 pt more |
| Menu | label 9 from its icon | 8 | same | −1 |
| A select's open list | row 10 at its sides, corner 10, at every size | the select's own: 6, 8, 10 and 7, 9, 10 | same | small −8, regular −4 |
| Toolbar | items 10 apart | 8, as its edges | same | −2 a space |
| Bar with no window controls | 12 at its start, 8 at its end | 8 and 8 | same | −4 |
| Popover | 4 from its button | agreed: 2, as a menu and a tooltip | same | same |
| Quick Look's header | 10 around its buttons | agreed: 8, as a toolbar | −4 | same |
| Code view | Copy 6 from the end; tag 18 tall with 6 at its sides; note 6 above and below; code 20 from its numbers | agreed: 8; 16 tall with 4; 8; 12 | +4 with a note | tag −4; code 8 pt nearer |
| Dialog | 14 at its top, 16 elsewhere; fields 8 apart | agreed for now: 20 on every side; fields 12 apart | +22 for a short form, +14 with no fields | same |

## Questions for the owner

1. **A text area: 6 or 4 above and below its text?** The pick is 6: a paragraph has more room, and
   three lines are 60 pt, as tall as a field and a select 12 apart. With 4 the first line is level
   with the text of a field beside it.
2. **A menu's icon to its label at 8:** does it stay? It was 9 (T337).
3. **A menu's rows: 10 or 8 at their sides?** A select's list needs the select's own sides to match
   its shape: 8 at the regular size. A menu can take 8 too, with a control's corner of 9, and then
   one rule holds for both. It can also stay at 10.
4. **A table's cells at 6,** seen with Files' folders and pictures.

A dialog's edge is 20 for now (owner, 2026-12-27: "Let's go for 20pt for dialogs for now. After some
use I'll decide if 16pt is better.").

## What macOS does with a text area

Asked of AppKit through its public calls, on macOS 27.2, with no window open:

- a one-line field is 24 pt tall, its text 4 pt from the top;
- the same field with three lines is 56 pt tall, its text 4 pt from the top and the bottom: so yes,
  the same space above and below;
- a bare text view, which an app places in a scroll view, has no space above its text at all (0, and
  5 at its sides): each app gives its own.

Our own growing text area, a message's compose field, already has a field's 4, because at one line
it is as tall as a field. It does not change.

## A select and the row over it

Today, small, regular and large:

| | Select | Row over it |
| --- | --- | --- |
| Height | 20, 24, 28 | the same |
| Label, and check mark over the chevron | | the same places |
| Width | | 4, 2 and 0 pt wider at each side |
| Corner | 7, 9, 10 | 10 |
| Gray | 231 in light, 69 in dark | 235 and 64: the same ink, on the menu's ground and not the window's |

Proposed: the row takes the select's sides and corner at each size. The list's own corner stays 12.

## In the canvas

Branch `kit/t454-spacing`, group Foundations/Spacing:

- "Spacing: the recipes": the table of `spacing.md`, each place drawn with its space;
- "Spacing review: …", one entry a family: buttons and fields, choices, lists, menu, a select and
  its list, Files' list, panels and dialogs, toolbars, feedback.

Each review entry has a switch, off at first, that draws the spaces with their numbers: orange for
one that changes, blue for one that stays.

## Not drawn

- **A table's rejected name (T887)** has a round open. A cell's side goes from 8 to 6, and the edit field reaches 5 pt past its text, so it still fits.
- **Header navigation (T545), split view (T822) and empty state (T951)** are not on `main` yet. They
  have a recipe, and no drawing here.
- **Apps' own screens.** They follow once the controls do.

## How far the copies can be trusted

- The field, text area, segmented control, sidebar, list, table, toolbar, code view and Files' list
  were compared with the library's own, on the Mac's off-screen render: no pixel differs, light and
  dark, at scales 1 and 2. A select's open list is the same at scale 2; at scale 1 its labels fall
  on other pixels. The pages are the hidden entries "Spacing check: …".
- The dialog, popover, Quick Look header, menu, tooltip and plain bar have the library's measures,
  but were not compared pixel by pixel.
- Nothing was rendered on Linux, and no workflow has run.
