# Overlays: the core primitives under popups, tooltips and dialogs

Status: designed, not built. This is the design the component library's second tranche (popup
surface, tooltip, popover, menu, select, dialog; `kit/design/components.md`, sections 4 and 10
to 13) builds on. Each primitive is named by what it means; how a backend draws it is the
backend's business (for Rune, `docs/backend.md`).

## What the components need

- A layer above the window's content, where a popup is drawn whatever clips or scrolls its
  trigger.
- Placement relative to an anchor: a side and an alignment, a gap, kept a margin away from the
  window's edges, flipped or shifted when it does not fit, sized to the space left, and hidden
  when the anchor scrolls out of view.
- Dismissal: a press outside, Escape, the anchor going away; the owner decides whether to close
  (an overlay asks, it does not close itself).
- Focus: moved into a popup or dialog when it opens, kept inside a modal one (Tab cycles), and
  given back, without a ring, to where it was when it closes.
- Frame-perfect (owner; D70): an overlay appears complete and placed in the first frame it is
  drawn, and is gone in the frame after it is removed. No entrance or exit motion, and never a
  frame with an empty, unsized or misplaced popup.
- Component states sent from React to the core: expanded, selected, highlighted, invalid (done:
  `docs/protocol.md`, "Props").

## The primitives

### `overlay` (a prop on a view)

`overlay: {"anchor": id | null, "side": "top"|"bottom"|"left"|"right"|"start"|"end"|"over",
"align": "start"|"center"|"end", "gap": pt, "margin": pt, "fit": "none"|"width"|"min-width",
"flip": bool, "shift": bool, "modal": bool, "scrim": bool}`

The node and its subtree are drawn in the window's overlay layer instead of in place. Without an
anchor it is placed in the window (a dialog: centred). With one, it is placed against the
anchor's drawn rectangle. `over` places it over the anchor so that the descendant marked
`overlay_target` lines up with the anchor (the macOS select: the menu opens over the button with
the selected item where the button's label is). `fit: "width"` makes it as wide as the anchor,
`min-width` at least as wide. `flip` moves it to the opposite side when the chosen side has no
room; `shift` slides it along the side to stay inside the margin. A modal overlay makes the
content below it inert; `scrim` draws the `scrim` colour behind it.

The core keeps overlays in a stack in the order they opened; the backend draws them in that
order above the content.

### `dismiss` (a bit in `ev`) and the `dismiss` event

With the dismiss bit (1024), the core sends `{"t": "dismiss", "id", "why": "outside"|"escape"|"anchor"}`
when the overlay should close: a press outside it (and outside its anchor; the press is not
passed through to what is below, so it does not also activate a control), Escape while focus is
inside it, or its anchor leaving the tree or scrolling out of view. Only the topmost overlay
receives outside presses and Escape. The client closes the overlay by removing it (or setting
its exit state); nothing closes without the client.

### `focus_scope` (a prop on a view)

`focus_scope: {"trap": bool, "initial": id | null, "restore": bool}`. When the node mounts, focus
moves to `initial` (or the first focusable node inside, or the node itself). With `trap`, Tab
and Shift+Tab cycle inside it. With `restore`, focus goes back to the node that had it before,
without the keyboard ring, when the scope unmounts, unless the user has moved focus elsewhere
since.

### `cancel_action` (a prop; built)

The pair of `default_action`: Escape presses the node while focus is in the window (or in the
modal overlay it belongs to), unless a field or an inner overlay uses Escape first. A dialog's
Cancel button carries it. `docs/protocol.md` has it.

### No motion

Overlays carry no enter or exit styles. Removal is immediate. The press that opens one and the
frame that shows it are measured (press to first frame) and held to a budget.

### Highlight tracking (menus and lists)

A `menu` or `listbox` role on a view with `highlight: "pointer+keys"` makes the core track one
highlighted item among its `menuitem` or `option` descendants: under the pointer, and moved by
the arrow keys, Home and End, and type-ahead on the items' labels; disabled items are skipped.
The core sets the item's `highlighted` state (so `highlighted:` styles apply with no round trip)
and sends `{"t": "highlight", "id", "item"}`. Return and Space press the highlighted item.

## Rune mapping (for `crates/backend-rune`)

`overlay` maps to Rune's portal into an overlay target with `anchored(key, side, align, gap)`,
`anchored_fit`, `anchored_margin` and `anchored_round`; `modal` and `scrim` to `modal(...)` and
`anchored_backdrop`; `dismiss` to Rune's outside-click and `on_escape` handlers; `focus_scope` to
`modal_trap`, `autofocus` and `focus_return`; `cancel_action` to `on_escape` on the window's key
layer; highlight tracking to `key_layer` with the arrow keys and Rune's hover tracking. What the
renderer does not offer: the `over` side (placing a descendant over the anchor) needs the
popup's own layout before placement. A measure pass in the backend would cost a frame with the
popup misplaced, which D70 forbids; it needs the renderer's anchored placement to take an offset
read from a descendant's layout in the same layout pass (an `anchored_target(key)` in Rune's
portal placement). Until then the `over` placement is not offered.
