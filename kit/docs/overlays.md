# Overlays: the core primitives under menus, popovers, tooltips and dialogs

Status: built (in-window), for the component library's second tranche: menu, context menu,
select, popover, tooltip and dialog (`kit/design/components.md`, sections 4 and 10 to 13). Each
primitive is named by what it means; how a backend draws it is the backend's business (for
Rune, `docs/backend.md`). What is not built is listed at the end.

## What the components need

- A layer above the window's content, where a popup is drawn whatever clips or scrolls its
  trigger.
- Placement against an anchor (a node, or a point such as the pointer): a side and an
  alignment, a gap, kept a margin away from the window's edges, flipped or shifted when it does
  not fit, and at most as long as the room left.
- Dismissal: a press outside or Escape asks the owner to close; an overlay never closes itself.
- Focus moved into a popup or dialog when it opens, kept inside a modal one (Tab cycles), and
  given back to where it was when it closes.
- Frame-perfect (D70): an overlay appears complete and placed in the first frame it is drawn,
  and is gone in the frame after it is removed. No entrance or exit motion, and never a frame
  with an empty, unsized or misplaced popup.
- Component states sent from React to the core: expanded, selected, highlighted, invalid
  (`docs/protocol.md`, "Props").

## The primitives

### `overlay` (a prop on a view)

```
overlay: { anchor?: key, at?: [x, y], side?: "top"|"bottom"|"start"|"end",
           align?: "start"|"center"|"end", gap?: pt, margin?: pt (8), fit?: bool,
           modal?: bool, outside?: bool (true), restore?: bool (true), passive?: bool }
```

The node and its subtree are drawn in the window's overlay layer instead of in place; they keep
their place in the tree for events, state and accessibility. `start` and `end` follow the
reading direction (D75). The node is placed in the same layout pass as the content, so the first
frame that draws it draws it in place.

- `anchor`: the key of the node it is placed against (its `id` prop, or `n<id>`). `at`: a point
  in the window instead (a context menu). With neither, it is laid out in the layer by its own
  style (a dialog's full-window scrim, which centres its panel).
- `side`, `align`, `gap`: where it goes. It flips to the opposite side when the chosen side has
  no room, and shifts along the side to stay `margin` points inside the window.
- `fit`: at most as long as the room on its side.
- `modal`: focus moves to its first focusable node and stays inside (Tab cycles); what is below
  cannot be pressed or focused. Escape sends `dismiss`; with `outside` (a menu), so does a press
  outside it. A dialog answers `dismiss` as its Cancel button.
- `restore`: when it closes, focus goes back to the anchor (or, for a modal one, to the node
  that had it when it opened).
- `passive`: the pointer and the keyboard pass through it (a tooltip).

The overlays are drawn in the order they were added, above the content.

### The `dismiss` and `context` events

- `dismiss` (bit 1024): `{"t": "dismiss", "id"}` when a modal overlay should close: Escape
  while focus is inside, or (with `outside`) a press outside it. The press is not passed to what is
  below it. The client closes the overlay by removing it.
- `context` (bit 2048): `{"t": "context", "id", "x", "y"}` on a secondary press (right-click, or
  Control-click on a Mac) on the node; `x` and `y` are the pointer in window points. A context
  menu opens there.

### `keys: ["*"]`

In a node's `keys`, `*` stands for any typed printable character without Command or Control:
it sends `keydown` with the character as `key`. Menus use it for type-ahead.

### No motion

Overlays carry no enter or exit styles. Removal is immediate.

## How the components use them

- Menu: the trigger opens it with a press, Return, Space or Down (first item highlighted) or Up
  (last); `{anchor: trigger, side: bottom, align: start, gap: 2, modal, fit}`.
- Select: below the trigger (default; `align: start`, at least as wide as the trigger), or over
  it, the macOS placement: a zero-size point inside the trigger, at the place where the chosen
  row's top-start corner must go, is the anchor, with `side: end, align: start, gap: 0`; the
  list then has the chosen row over the trigger's label. Near the window's edges it shifts up or
  down to stay inside, as on macOS.
- Context menu: `{at: pointer, side: end, align: start, modal, restore: false}`.
- Popover: `{anchor, side: bottom, gap: 4, modal}`, closed by a press outside or Escape.
- Tooltip: `{anchor, side: top, align: center, gap: 2, passive}`, opened by the component after
  700 ms of rest (at once within 400 ms of another closing).
- Dialog: no anchor; a full-window scrim with `{modal, outside: false}`; Return presses the
  default button (`default_action`); Escape sends `dismiss`, which the dialog answers as Cancel.
- Menu items track the pointer and the arrow keys in React: each change is a round trip (an
  event in, a `highlighted` state out), within a frame on the machines measured.

In a canvas preview (`<Preview>`), an overlay shown open is not modal, so the canvas's own
controls keep working; a dialog draws in place, over its stage.

## Rune mapping (in `crates/backend-rune/src/overlay.rs`)

The root of the window carries an overlay target; a node with `overlay` is portalled into it
from where it stands (`El::portal`), so it keeps its logical owner. `anchor` maps to
`anchored(key, side, align, gap)` (or `anchored_fit`) with `anchored_margin`; `at` to a
zero-size stub at the point used as the anchor; `modal` to `modal_tx` (focus trap, inert
background, Escape and, with `outside`, an outside press send `dismiss`);
`restore` to `focus_return(anchor)`; `passive` to `inert`; `context` to `on_secondary_press`.

## Not built yet

- Another window for menus that leave the window. Rune has native popup menus and a popup
  surface on Wayland; the core has no primitive for an overlay in its own window. Until one
  exists, a menu near the window's edge flips or shifts inside the window.
- Highlight tracking in the core (`highlight: "pointer+keys"` on a menu or listbox, with the
  `highlighted` state set without a round trip). Today React tracks it.
- `over` as a side of its own (placing a descendant of the popup over the anchor, read from the
  popup's layout in the same pass). The select's over placement works around it with the point
  inside the trigger, which assumes rows of 28 pt.
- Scrolling inside a popup that is longer than the room (`fit` limits the length; the style has
  no one-axis `overflow-y-auto` yet).
- Near the window's end edge, the over placement flips to the start of its point rather than
  shifting.
