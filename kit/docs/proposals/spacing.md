# One set of spacing values and rules (T454)

**The scale is chosen: A** (2, 4, 6, 8, 10, 12, 16, 20, 24, 32). The owner, 2026-12-24: "Let's keep
the macOS steps for now."

What follows from it is in two newer documents: the recipes a designing agent applies,
[spacing.md](../spacing.md), and the review of the base controls,
[spacing-controls.md](spacing-controls.md). This one is the comparison the choice was made from,
written 2026-12-22, with scale D added on 2026-12-23 at the owner's ask (section 4a). Where a value
here and a recipe differ, the recipe is the newer one.

The owner, 2026-12-22: "I think we should start work on standardizing the padding/margin options
used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the
place right now."

## In short

- **The values are not the main problem; the places are.** The library and the apps use 24
  spacing values in 445 places, and 94% of those uses are already on a ten-step scale. What wanders
  is the kind of place: an icon is 3, 4, 6, 8, 9, 10 or 12 pt from its label depending on the
  file; a row's text starts 14, 16 or 18 pt from its list's edge; a panel's padding is 6, 8, 12,
  14, 16 or 24.
- **The library is nearly consistent; the apps are not.** The library has 79 spacing uses (its
  controls take theirs from `scale.ts`), almost all on the scale and most of them measured. The
  apps and prototypes have 366, chosen one screen at a time, because there is no named place to
  reach for.
- **The pick, scale A:** 2, 4, 6, 8, 10, 12, 16, 20, 24, 32. It is the 4 pt grid with the
  three small steps macOS and our control scale already use (2, 6, 10), and 14 named rules that
  say which step each kind of place takes. Two alternatives with fewer steps, B and C, are shown
  in the same entry.
- **Scale D, the owner's ask (2026-12-23):** C with 12, so 4, 8, 12, 16, 24, 32. It holds every
  layout place within 4 pt of today but two: a page's edge (up to −16) and the space between
  sections (+8, as in A and B). It cannot hold the controls' own 6 and
  10 pt or the menu's 9 and 10. Section 4a says where it bends, screen by screen.
- **Enforced** by a check that refuses a spacing value outside the scale. Each deliberate value
  is a named token with a comment and a task, so it cannot grow.

## 1. What was measured

A script (kept under the worktree's `build/`, not tracked; it becomes the check of section 8 in
stage 2) read every Tiwi declaration in `kit/packages/components/src`, `kit/apps/*` and the Rust
`tiwi!` blocks in `kit/crates`: 1,790 declarations. It took every padding, margin, gap, inset and
position class, every `className` and `tw` string, and every inline style with a literal spacing
value. The repository's `apps/` folder has no apps yet.

| Where | Spacing uses | Files | Distinct values |
| --- | --- | --- | --- |
| The library (`packages/components/src`, entries left out) | 79 | 16 | 14 |
| The apps and prototypes (`kit/apps`, entries left out) | 366 | 62 | 23 |
| Both | 445 | 78 | 24 |
| The canvas's own entries and pages | 591 | 80 | 33 |
| Rust `tiwi!` blocks (examples and tests only) | 4 | | |

The library's controls do not appear in these counts: their side padding (6, 8 and 10 pt) and
their icon-to-label gap (4, 6 and 6 pt) are one table, `SCALE` in `scale.ts`, applied as the
element's style.

How often each value is used, in the library and the apps:

| pt | 1 | 2 | 3 | 4 | 6 | 7 | 8 | 9 | 10 | 12 | 13 | 14 | 16 | 18 | 20 | 22 | 24 | 28 | 32 | 40+ |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Uses | 2 | 17 | 4 | 70 | 41 | 1 | 106 | 1 | 24 | 91 | 2 | 9 | 42 | 4 | 2 | 2 | 7 | 1 | 6 | 8 |

Eight values carry 95% of the uses: 8, 12, 4, 16, 6, 10, 2 and 24.

## 2. By kind of place: where the disagreement is

Each use was sorted by hand into the kind of place it spaces (343 of the 445; the rest are inside
one-off prototype layouts). The values are read from the code.

| Kind of place | Values found (pt, uses) | Most common | Who disagrees |
| --- | --- | --- | --- |
| A control's side padding | the library: 6, 8, 10 by size; hand-made controls: 12 (7), 8 (7), 4 (4), 6, 10, 16 | the scale | the prototypes' own buttons and fields (demo, desktop, web demo, launcher field) |
| An icon or a mark to its label | 8 (12), 6 (9), 12 (6), 10 (5), 4 (2), 3, 9 | 6 to 8 | the table 4; the menu 9; the list's picture 8; the control center 10; the launcher 8 to 12; the Tasks app's notice and problems 8 |
| Between controls in a row | 8 (10), 4 (9), 12 (4), 6 (4), 2 (4), 10 | 8 | the toolbar 10; the window bar 12; the Tasks app's composer and preview button 12; the docks 6 |
| A row: inset from the list's edge, and text from the selection | list 10 + 6 = 16; sidebar 10 + 3 + 3 = 16; table 10 + 8 = 18; menu 4 + 10 = 14; Tasks 10 + 6 = 16; launcher 6 + 10 = 16 | text at 16 | the table (18); the menu (14, settled) |
| A list's ends | 3 (list, Tasks list), 4 (menu), 7 (Tasks sidebar, to level its first row) | | |
| A panel's, card's or popover's padding | 12 (25), 16 (10), 8 (9), 14 (5), 4 (4), 6 (4), 18, 24, 10 | 12 | the Tasks app's choice boxes 16 × 12; control center 16; folder panel 24; now playing 14 |
| A box of text in a page (notice, code, thread entry) | 12 × 8 mostly; 12 × 10, 12 × 6 | 12 × 8 | the materials panel and the composer 12 × 10 |
| A sidebar's own inset | 4 (6), 10 (3), 8 (3), 12 (3), 6, 7 | | |
| A toolbar: inset, height, gaps | inset 8 (all); items 10; groups 4; window bar 12 | | the toolbar's 10 against its own 8 inset |
| A dialog | top 14, sides and bottom 16; title to text 8, text to body 12, body 8, body to buttons 16, buttons 8 | | the top (14) against the sides (16) |
| A form | label above its field 4 (5); field to field 12 (3) or 8 (5); label beside its value 12 or 8 | | the Tasks details pane 12 beside, the control center 8 |
| Between sections of a page | 12 (14), 16 (8), 8 (8), 4 (6), 24, 32, 40 | 12 | |
| A window's content edge | 16 (5), 24, 20, 32, 12; the unified card 8 | 16 | the Tasks details pane 24 sides, 20 top, 32 bottom |

## 3. The values off the grid, and where they came from

| pt | Where | Why, where the code or the design notes say | Deliberate |
| --- | --- | --- | --- |
| 1 | the window bar's `pt-px`; an app icon's minis | the divided bar keeps its title centred over its 1 pt line | yes (a line) |
| 3 | the list's and Tasks list's ends | the scroll bar's knob level with the first row (T128); the value itself is not measured | no |
| 3 + 22 + 3 | the sidebar row | icon 16 centred in a 22 pt column: the icon at 16, the label at 38, as measured on macOS | the result is; the pieces are not |
| 7 | the Tasks app's sidebar | its first row level with the list's (the owner, T150): 4 + 3, derived | derived |
| 9 | the menu's icon to its label | the owner's, in the Dropdowns round (T337) | yes |
| 13 | the window bar's start | the first light's centre on the corner's diagonal, 19 pt from both edges | yes |
| 13 | the sidebar's indent per level (a constant) | AppKit's outline view, measured | yes |
| 14 | the dialog's top | the reference app's value (tokens.md); no reason written | no |
| 14 | the menu's separator and group label | aligned with the labels: 4 + 10, derived | derived |
| 14 and 18 | the system overlay, liquid overlay and now playing pills | no reason written; another agent's design round | listed only |
| 18 | the table's first header cell | aligned with the cells' text: 10 + 8, derived | derived |
| 22 | the system overlay's gap and bottom | no reason written; another agent's design round | listed only |
| 28 | Messages' thread top | the header's height, derived from the lights' centre and the card's inset (a check holds them together) | derived |

A `-2` (the toolbar subtitle's top margin) is measured against macOS's own title and subtitle
pair (T212, the owner's choice among twelve): it stays.

## 4. The scale

| Scale | Steps | Uses already on it | Off it | The furthest move |
| --- | --- | --- | --- | --- |
| **A, the pick** | 2, 4, 6, 8, 10, 12, 16, 20, 24, 32 | 406 of 432 (94%) | 26 | 4 pt (18 to 16, 14 to 12 or 16) |
| B | 2, 4, 6, 8, 12, 16, 24, 32 | 380 (88%) | 52 | 4 pt |
| C | 4, 8, 16, 24, 32 | 231 (53%) | 201 | 4 pt, on 201 uses |
| D, C with 12 | 4, 8, 12, 16, 24, 32 | 322 (75%) | 110 | 4 pt, on 110 uses |

(The uses of 32 pt or less; the eight larger values are layout sizes, a plate's place on a screen,
and are not spacing.)

What each step holds in A: 2 for joined and hairline-close things (a segmented control's track); 4
for things that belong together (a toolbar group, a label above its field, a list's ends); 6 for
an icon to its label and a row's text from its selection; 8 between controls, the toolbar inset,
a box's top and bottom; 10 for a row's inset from its list's edge and a large control's side; 12
for a panel's padding and between a form's fields; 16 for a card's or a large panel's edge; 20 for
a page's and a dialog's edge; 24 between sections; 32 for the room round an empty state.

**Why A.** It keeps every value the owner has already chosen or that was measured on macOS: the
control scale's 6, 8 and 10 (T035), the toolbar's 8 (T126), the sidebar selection's 10 pt inset
(measured), and adds macOS's 20 pt edge. The reduction comes from the rules (section 5): every
place of one kind takes one value. B saves two steps but moves every row's inset and the menu the
owner just settled; C is the fewest steps, and it shows what that costs: 12, the most common panel
value, becomes 16, everything gets airier, and the control scale's 6 stays as an exception.

## 4a. Scale D: C with 12

The owner, 2026-12-23, in the task's thread: "I tend to think that less is often beneficial when it
comes to this, at least early on. Could you try expanding C with 12?"

D is 4, 8, 12, 16, 24, 32: six steps where A has ten. It keeps 12, the most common panel and field
value, which C lost. Against A it has no 2, 6, 10 or 20.

Counted again on the tree merged with `main` on 2026-12-23, without this comparison's own copies:
482 uses, 23 values (the count of 2026-12-22, in sections 1 and 4, had 440 above zero, and 24). D
holds 352 of the 474 uses of 32 pt or less (74%); A holds 447 (94%), B 416 (88%), C 257 (54%). Of
the 122 that D does not hold, 95 are A's four extra steps:

| Step D lacks | Uses | Where | Under D |
| --- | --- | --- | --- |
| 2 | 19 | the segmented control's track; a shortcut's strokes; the toolbar subtitle's −2; the Tasks app's optical 2 pt nudges; the prototypes' tight clusters | 4, or 0, or an exception |
| 6 | 45 | a row's text from its selection (list, Tasks list); the text area's inset; a sidebar badge; the code view's header; most of the prototypes' docks, cards and clusters | 4 or 8 |
| 10 | 27 | every row's inset from its list's edge (list, sidebar, table); the menu row's sides; the toolbar's items; the launcher's and Messages' rows | 8 or 12 |
| 20 | 4 | the top of the Tasks app's details and report panes; the markdown list's indent; a prototype's layout | 16 or 24 |

Not counted in those 482 uses, because they are numbers in `scale.ts` and not classes: every
control's side inset, 6, 8 and 10 by size, and its icon to its label, 4, 6 and 6. The owner settled
that scale in T035. D holds the 8 and the 4. The 6s and the 10 are an exception to D, or the
controls change.

### Screen by screen, against today

What moves on each of the five screens under D, and where it bends. The entry draws each of these.

| Screen | Under D | The largest move |
| --- | --- | --- |
| A window | Toolbar items 10 to 8 apart. Sidebar: rows 8 in with 8 inside, so the selection is 2 pt wider on each side; the icon stays at 16, the label moves 38 to 40, because no 6 pt step is left for the icon's gap. Table: text 18 to 16 from the card; icon to name 4 to 8. | +4, the table's icon to its name |
| A settings page | Page edge 24, 20, 32 to 16, because D has no 20. Groups 16 to 24 apart; a group's title to its panel 6 to 8; a label to the description under it 2 to 0. A panel's sides (12) and a row's top and bottom (8) are on D and stay. | −16, the page's bottom; −8 its sides; +8 between groups |
| A form in a dialog | Top 14 to 16; sides and bottom stay 16; body 8 to 12. | +4 |
| A menu | Forced: sides 10 to 8, icon to label 9 to 8, separator and group label 14 to 12 from the edge. These are the values the owner settled in T337. | −2 |
| A list | Rows 10 to 8 in, content 6 to 8 inside: the picture and the text stay where they are, and the selection is 2 pt wider on each side. Ends 3 to 4. | 2, the selection's edge |
| Inside the controls | Kept as today in every set of the entry: sides 6, 8, 10; icon to label 4, 6, 6; the segmented track 2. If D held there, it would be 4, 8, 8 and 4, 4, 4 with track 0 (rounded down), or 8, 8, 12 and 4, 8, 8 with track 4 (rounded up). The entry draws all three rows. | ±2 a control's side, ±2 its icon; the track 2 to 0 or 4 |

### Where D truly bends

- **The controls.** Rounded down, a large button loses 2 pt a side and its icon crowds its label.
  Rounded up, a large button gains 2 pt a side and a regular one's icon moves 2 pt away. Either way
  every control changes, and the control scale was settled (T035). The question for the owner:
  should the control scale stay an exception to D, as one table in `scale.ts`, or should it move
  onto D?
- **The segmented control's track.** With no 2, the track either disappears around the selected
  segment (0) or doubles (4). Both are drawn in the entry.
- **The menu.** It cannot keep T337's 9 and 10 under D. The entry shows it forced onto 8 and 8,
  which moves its labels 3 pt nearer the edge. The question: is the menu a named exception, or
  does it move?
- **Pages and dialogs.** A has 20, macOS's documented default (section 9). D has no 20, so the edge
  is one of its two neighbors, 16 or 24. The entry shows both: "D: C with 12, edge 16" and "D, edge
  24". 16 is what dialogs have today, and takes 8 pt off a settings page's sides. 24 is what that
  page's sides have today, and adds 8 pt to a dialog's (10 at its top), and 8 above its buttons.
- **A row's inset.** macOS's measured 10 pt sidebar inset becomes 8, with the row's content 8
  inside instead of 6. The icon or picture stays where it is; what shows is the selection, 2 pt
  wider on each side.

- **A row's description.** The settings prototype sets it 2 pt under its label. D has no 2, so it is
  0 in the entry, and a row with a description is 2 pt shorter. The two lines of the library's list
  already sit like that.

Nothing was added back to D. The places above are where it would need a step it does not have.

## 5. The named rules

One name for each kind of place. A developer writes the name (`p-panel`, `gap-controls`), never the
number, for these places; the number lives once, in the theme.

| Name | A | B | C | D | Today | The place |
| --- | --- | --- | --- | --- | --- | --- |
| control's side (`scale.ts` `pad`) | 6 / 8 / 10 | the same | the same, an exception | the same, an exception | the same | a control's text from its edge, by size |
| `gap-icon` (`scale.ts` `gap`) | 4 / 6 / 6 | 4 / 6 / 6 | 4 / 6 / 6 in controls (an exception), 8 in rows | as C | 3 to 12 | an icon of 16 pt or less to its label, in a control and in a row |
| `gap-media` | 8 | 8 | 8 | 8 | 8 to 12 | a picture of 32 pt or more to its text |
| `gap-related` | 4 | 4 | 4 | 4 | 2 to 6 | controls that read as one cluster (a toolbar group, tabs); a label above its field; rows of read-only values |
| `gap-controls` | 8 | 8 | 8 | 8 | 6 to 12 | between controls in a row or a column; a toolbar's items; a dialog's buttons |
| `gap-fields` | 12 | 12 | 16 | 12 | 8 to 16 | between a form's fields; between the blocks of a panel or a dialog's body |
| `gap-section` | 24 | 24 | 32 | 24 | 8 to 40 | between the sections of a page |
| `inset-row` | 10 | 8 | 8 | 8 | 6 to 10 | a row's selection from its list's edge (list, sidebar, table) |
| `pad-row` | 6 | 8 | 8 | 8 | 3 to 10 | a row's content from its selection's edge: its text at 16 in A, B and D |
| `inset-list` | 4 | 4 | 4 | 4 | 3, 4, 7 | above a list's first row and below its last (the table's 8, the owner's in T521, stays) |
| `inset-box` | 12 × 8 | 12 × 8 | 16 × 8 | 12 × 8 | 12 × 6 to 16 × 12 | a box of text in a page: a notice, a code block, a thread entry |
| `inset-panel` | 12 | 12 | 16 | 12 | 6 to 24 | a popover, a card, a floating panel |
| `inset-page` | 20 | 16 | 24 | 16 or 24, both shown | 12 to 32 | a dialog's edge; a window's content that is a page (settings, details) |
| `inset-toolbar` (exists: `TOOLBAR_INSET`) | 8 | 8 | 8 | 8 | 8 | above and below a toolbar's controls, its last control from the window's edge, the card from the window's edges |
| menu's sides and icon to label | 10, 9 (exceptions) | 8, 8 | 8, 8 | 8, 8, forced | 10, 9 | a menu row (T337) |

Two things follow from the rules:

- **The toolbar's white space is equal everywhere.** Its items are 8 apart, the same 8 as above,
  below and at its end (today 10 between items). The owner, 2026-12-18 (T126): "the same space
  above and below the controls that we have on the sides".
- **One value for one kind of place, on every screen.** A single screen does not get much
  simpler (the entry's window takes 4, 6, 8 and 10 in A, and 3, 4, 8 and 10 today); what changes
  is that a row, a panel or an icon's gap is the same in the Tasks app as in the library.

The menu keeps its own measures (4 pt ends and inset, 10 pt sides, 9 pt icon to label, 32 pt
before a shortcut), which the owner settled in the Dropdowns round (T337); in B and C it is moved
to the scale (8 and 8), so the switch shows what that would change.

### Names or the bare scale

**Proposed: both.** The scale is the only set of bare numbers allowed; the 14 places above have
names. With names, a rule changes in one line of the theme (as the control scale changes in one
line of `scale.ts`), a reviewer reads intent instead of arithmetic, and a check can tell a
deliberate exception from a stray. With the bare scale and written rules only, nothing in the code
says that the 12 in a popover and the 12 between fields are different decisions, and the next
change of one moves the other by accident, which is how the values wandered.

**What the style system can express today.** Named spacing needs no new feature:

- A `--spacing-<name>` variable in the theme (`kit/design/theme.css`) gives `p-<name>`, `px-`,
  `gap-<name>`, `ms-<name>` and the rest. Tried with the TypeScript resolver on this branch:
  `p-panel`, `gap-panel`, `px-inset-regular` and `ms-panel` resolve to the theme's value. The Rust
  resolver reads `--spacing-<name>` too (`crates/style-resolve/src/utility.rs`, `spacing`), by its
  source; not run.
- What differs by control size stays in `scale.ts`, applied as style, as the controls do now.
- Not expressible yet: start and end padding are the core's left and right (D75; the reading
  direction is open, Q86), which is unchanged by this.

## 6. What would change, under A, most visible first

The library:

| Component | Today | A | Moves |
| --- | --- | --- | --- |
| Dialog | top 14, sides and bottom 16; body 8; body to buttons 16 | 20 all round; body 12; body to buttons 20 | +6 top, +4 elsewhere: the content 8 pt narrower, the dialog about 14 pt taller, more with a body |
| Toolbar | 10 between items | 8 | −2 a gap: a full toolbar's items about 10 pt closer |
| Table | cell sides 8; first text 18 from the card; icon to name 4 | 6; 16; 6 | −2 the first column, −4 between columns, +2 the icon |
| List, Tasks list | ends 3 | 4 | +1 |
| Tasks sidebar | 7 (4 + 3) | 8 (4 + 4) | +1, derived |
| Sidebar | 3, a 22 pt column, 3 | 6, the 16 pt icon, 6 | none: the same pixels |
| Menu, popover, segmented control, code view, window card, key caps, controls | on the scale | | none |

The Tasks app:

| Place | Today | A | Moves |
| --- | --- | --- | --- |
| Details pane | 24 sides, 20 top, 32 bottom; sections 16 apart; label to value 12 | 20; 20; 20; 24; 8 | −4 sides, −12 bottom, +8 between sections, −4 beside |
| Choice and design round boxes | 16 × 12 | 12 × 8 (`inset-box`) | −4 each way |
| Notice and problems: icon to text | 8 | 6 | −2 |
| Composer's foot, preview button | 12 between controls | 8 | −4 |

The prototypes (desktop, launcher, app grid, lock screen, notifications, control center) hold 230
of the apps' 366 uses, 12 of them off scale A (the 14, 18 and 22 of the overlays and the now
playing panel). How many of the rest a rule would move was not counted one by one: the places of
section 2 show the kinds (icon gaps of 8 to 12, panels of 14 to 24, docks at 6). Several are in
other agents' open design rounds; this task lists them and moves none until those rounds end.

## 7. What stays an exception, and why

Each one becomes a named token with its reason and its task, so that it is visible and cannot
grow:

| Token (proposed) | pt | Why |
| --- | --- | --- |
| `menu-icon` | 9 | the owner's, T337 (in A; B and C would end it) |
| `menu-row` sides | 10 | T337, the same (in A, 10 is on the scale anyway) |
| `window-lights` | 13 | the first light on the corner's diagonal (windowFrame.tsx) |
| `outline-indent` | 13 | AppKit's outline indent, measured (sidebar.tsx) |
| the toolbar subtitle's −2 | −2 | macOS's title and subtitle pair, measured (T212) |
| a field's text inset and a label's `lower` | fractions | glyphs on whole device pixels (scale.ts, T212) |
| a tooltip's side, a control less its 0.5 pt edge | fractions | the hairline's room |
| 1 pt | 1 | a line's room (the divided bar's separator) |

Derived values (the menu's 14, the table header's start, the Tasks sidebar's offset) are not
exceptions: they are written as the sum of the names they come from.

## 8. How it is enforced

A check in `packages/components/test/style-rules.test.mjs`, beside the control-scale rule, for the
library and every app:

- Every padding, margin, gap and space class, in Tiwi templates, `className` strings and `tiwi!`
  blocks, is a named spacing token or a bare step of the scale. An arbitrary value (`p-[13px]`) and
  an off-scale step (`p-3.5`) are refused, with the file, the line and the nearest step.
- A named token whose value is not a step is allowed only if it is in the check's `EXCEPTIONS`
  table, with its task and its number of uses, as the structure check's `MEASURED` is: a new
  deliberate value is a line in that table, with a comment, reviewed like any rule change.
- The numbers in `scale.ts` and `window-context.ts` are read by the check too: each on the scale
  or excepted.
- Not checked: heights and widths (they are sizes: a row's height comes from the control scale and
  `SIDEBAR_ROW_HEIGHT`), positions of drawn overlays, and the canvas's own entry pages, which use
  bare steps but no names.

## 9. Against macOS's own metrics

From public documentation and what is visible from outside; no private headers or tables.

| Place | macOS | Source | A |
| --- | --- | --- | --- |
| Between sibling controls | 8 | Apple's Auto Layout guide (archived): Interface Builder's standard space between siblings; NSStackView's default spacing is also 8 | `gap-controls` 8 |
| A view to its window's edge | 20 | the same guide: standard space to the superview's edge | `inset-page` 20 |
| Stacked regular controls | at least 6 | a public layout guide that summarizes the classic Mac guidelines (third-party, not Apple) | 8 between controls, 4 within a cluster |
| Space between groups | 12 to 24 | the same third-party guide | `gap-fields` 12, `gap-section` 24 |
| Above a dialog's bottom buttons | 12 | the same | 20 (body to buttons) |
| A group box's inside | 16 | the same | `inset-panel` 12 (our panels are lighter than group boxes) |
| A sidebar selection's inset | 10 | measured on macOS by this project (sidebar entry's note) | `inset-row` 10 |
| A toolbar's last item from the edge | 8 | measured by this project (tokens.md, "Corners") | `inset-toolbar` 8 |
| An outline's indent | 13 | measured by this project | the exception `outline-indent` |

Current Apple guidelines describe layout through the system's margins and guides rather than in
numbers; the 8 and 20 are the older documented defaults.

## 10. The canvas entry

The entry "Spacing: one scale (compare)" was removed once the scale was chosen; the history of the
branch `kit/t454-spacing` keeps it. The entries of the review replace it
([spacing-controls.md](spacing-controls.md)). It was made so:

**"Spacing: one scale (compare)"**, in Foundations/Spacing, on branch `kit/t454-spacing`. A switch
at its top: Today, A, B, C, and D twice, with a page's and a dialog's edge at 16 and at 24. It
opens on D with 16. Five screens, each a copy in `kit/apps/prototypes/spacing/` that takes
its spacing from the set chosen (`spacing-sets.ts`), so the six sets are the same drawing with only the
spacing changed:

- a window: the library's frame and toolbar controls, a copy of the sidebar's rows and of a
  table's header and rows, in the unified card;
- a settings page in a window, with grouped rows as in the settings prototype (T372; the owner,
  2026-12-23: "In the setting panel, can you show grouped rows like we have in the settings
  prototype."): a title, rows on a rounded panel with hairlines between them, the label at the start
  and a small control at the end, a footnote. "Today" there is the prototype's own spacing inside
  and between the groups, which is not on `main` yet, and the Tasks app's details pane's for the
  page's edge. A label and its control are at least 12 apart today and 8 in the sets; no row of this
  screen is long enough to show it;
- the Tasks app's new task form in a copy of the dialog, with large controls;
- a menu, a copy of the library's;
- a list of two lines with pictures, under a header.

Under each screen, a line says what moves on it against today, in points. Under D, a panel
beside the list draws what it cannot hold inside the controls: buttons of the three sizes and a
segmented control, as today, rounded down onto D and rounded up onto D.

Each set also has a hidden entry in Lab/Spacing, for pictures.

**What is not shown:** controls' insides, except in D's panel (the screens' controls are
the library's and do not change); the
popover, the code view, the empty state and the key caps; the prototypes' own screens; the frame's
title bar without a toolbar. Today's copies were compared by eye with the library's own menu and
sidebar entries at scale 1 (the menu's icon and label land on the same points); not pixel by pixel.

## 11. For the owner

Answered on 2026-12-24: scale A. The dialog's edge and the menu are asked again in
[spacing-controls.md](spacing-controls.md), now that both can be seen side by side. The questions as
they were asked:

Asked first, on 2026-12-22. The owner answered "Not yet" and asked for D (section 4a).

1. **The scale:** A (the pick), B or C?
2. **A dialog's edge:** 20 pt, macOS's (A), or 16 as today (B)?
3. **Menus:** keep them as settled in T337 (9 pt from icon to label, 10 pt sides: the pick), or put
   them on the scale (8 and 8)?
4. **Names for places** (`p-panel`, `gap-controls`: the pick) or the bare scale with written rules?
5. **The toolbar's items:** 8 apart, equal to its inset (the pick), or 10 as today?

Stage 2 starts after the answer: the names in the theme and in `component-style.md`, the library
and the apps moved to them as a design round for what changes visibly, the check, the pictures, and
an entry in `changes.md`.

### After D (2026-12-23)

1. **The scale:** D, or A? Under D the layout places hold within 4 pt of today, except a page's
   edge, which goes to 16, and the space between sections, 16 to 24 (24 in A too).
2. **The controls under D:** keep the control scale (6, 8, 10; icon 4, 6, 6; track 2) as the one
   exception, in `scale.ts`, or move the controls onto D, rounded down or rounded up? My pick: keep
   it. It was settled in T035, and every control would change.
3. **The menu under D:** keep T337's 10 and 9 as a named exception, or move it onto 8 and 8, as the
   entry shows? My pick: keep it, as settled.
4. **A page's and a dialog's edge under D:** 16, as dialogs are today, or 24, as the settings page's
   sides are today? My pick: 24. It leaves the page's sides alone, and a dialog's large controls
   have the room. (The owner asked on 2026-12-23 why D's edges were narrower than A's; until then
   the entry showed only 16.)
