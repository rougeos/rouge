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
  So does the window's being left, for an overlay that a press outside closes (T560): a menu, a
  popover, a select, a context menu. A window is left when it stops being the active one or loses
  the keyboard to anything but a popup of its own ([backend.md](backend.md), "The active look").
  A shell piece that takes the keyboard, such as the launcher, closes them too, though the window
  keeps its active look, as on macOS with Spotlight (D63).
  Only a window that was in use can be left, never one that never was (a picture, an off-screen
  snapshot); a dialog stays. The case of
  a window chosen by a switching key, from no focus, is unchecked until our compositor has that key.
- Focus moved into a popup or dialog when it opens, kept inside a modal one (Tab cycles), and
  given back to where it was when it closes.
- Frame-perfect (D70): an overlay is placed and laid out whole in the first frame it is drawn,
  and never a frame with an empty, unsized or misplaced popup. Once removed it is gone in the
  next frame, or fades as its style asks ("Leaving", below).
- Component states sent from React to the core: expanded, selected, highlighted, invalid
  (`docs/protocol.md`, "Props").

## The primitives

### `overlay` (a prop on a view)

```
overlay: { anchor?: key, at?: [x, y], side?: "top"|"bottom"|"start"|"end",
           align?: "start"|"center"|"end", gap?: pt, margin?: pt (8), fit?: bool, within?: key,
           modal?: bool, outside?: bool (true), restore?: bool (true), opener?: key, passive?: bool }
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
- `within`: the key of a node that it stays inside instead of the window, `margin` points in; with
  `fit` it is no longer than that node leaves, along the side too. It is worked out in the same layout
  pass, so it follows when that node moves or changes size. Quick Look's panel stays so between a
  window's bars (T2324). Such an overlay is always drawn in the window, never in a surface of its own.
- `modal`: focus moves to its first focusable node and stays inside (Tab cycles). With no
  anchor (a dialog), a field that asks for the focus is brought into view in the area that scrolls
  around it. What is below cannot be pressed or focused. Escape sends `dismiss`; with `outside` (a menu), so does a press
  outside it. A dialog answers `dismiss` as its Cancel button.
- `opener`: the key of the control that opened it, where the anchor is another element (the shape an
  item of a bar draws inside what is pressed): focus goes back to it, not to the anchor.
- `restore`: when it closes, focus goes back to the anchor (or, for a modal one, to the node
  that had it when it opened); a menu that opened over a text
  field gives it back to the field, whatever its anchor.
- `passive`: the pointer and the keyboard pass through it (a tooltip).

The overlays are drawn in the order they were opened, above the content, one that is leaving
included.

### The `dismiss` and `context` events

- `dismiss` (bit 1024): `{"t": "dismiss", "id"}` when an overlay should close. One that is not
  modal (a Quick Look panel): Escape, wherever the focus is, unless a menu or a dialog over it or the
  focused field uses it; a cancel button under it does not hear that Escape. A modal one: Escape
  while focus is inside, or (with `outside`) a press outside it, or (with `outside`, not
  `passive`) its window losing the focus it had (`overlay::window_left`, one event for each such
  overlay open, in the order of their ids). The press is not passed to what is below it. The
  client closes the overlay by removing it.
- `context` (bit 2048): `{"t": "context", "id", "x", "y"}` on a secondary press (right-click, or
  Control-click on a Mac) on the node; `x` and `y` are the pointer in window points. A context
  menu opens there. The menu key and Shift F10 send it too, for the focused element or the nearest
  around it that listens, at that element's bottom start corner, where no `keys` claim `ContextMenu`.
  A template row's says its record (`row`, [lists.md](lists.md), "A menu for the rows").

### `keys: ["*"]`

In a node's `keys`, `*` stands for any typed printable character without Command or Control:
it sends `keydown` with the character as `key`. Menus use it for type-ahead.

### Leaving

The owner, 2026-12-23 (T291, T760): "For dropdowns and menus: instant entrance, and standard exit."
An overlay's motion is its own style, as any element's ([motion.md](motion.md)):

| Overlay | Appears | Leaves |
| --- | --- | --- |
| Menu, submenu, context menu, menu bar's menu, select's list | at once | fades and shrinks to 96% (0.2 s) |
| Popover | fades in and grows from 96% (0.25 s) | the same as a menu |
| Tooltip, dialog | at once | at once |

- **A closed overlay is gone, but for its picture.** It leaves the tree in the commit that removes
  it. It takes no press, hover or key while it fades, what is behind it can be pressed, and the
  focus goes back in that same commit. The press outside that closes a menu is still not passed on;
  the next one is.
- **A chosen row blinks while its menu leaves** (T1592; the owner, 2026-12-26: "For menus: One
  blink, 100ms, when the menu leaves."). From the choice the menu takes nothing more. The choice
  runs once that is drawn, a frame later and 50 ms at most (`native.afterDrawn`); on Linux what is
  pressed or typed meanwhile is held and arrives after it. The menu goes from the tree as any
  does, its picture stays 0.1 s (`exit-delay-100`), the chosen row unlit for half and lit for half
  (`loop-blink`), then leaves by the standard exit. Reduce Motion: the blink stays. On macOS no key
  is held, so a choice by Return or Space has no blink. A menu that another replaces, or that goes
  with its page, goes at once. In a surface of its own the popup is told it is finished
  (`rouge_popup_exit_v1` version 2, `finish`) at the choice, before the choice runs: its grabs
  end, here and in the renderer (`PopupHost::release_grab`), so that the keys after it are the
  window's and what opens next has the keyboard; it takes no input, it is drawn, and it is
  destroyed 0.1 s after the menu has left the tree, or when another menu opens in the same window.
  The menus above a submenu leave with it. A key pressed in the same instant as the choice is
  already on its way to the menu's surface, and is lost: the window has the keyboard back about
  4 ms after Return (3.5 to 4.3 ms, hosted arm64), sooner than a person types the next key (T2001).
  On a compositor without version 2
  the popup goes at once.
- **A menu that takes another's place.** In a commit that opens a menu or a list box, whatever that
  commit closes goes at once: along a menu bar, or between submenus, two menus are never drawn
  together. A dialog that a choice opens does not cut the menu's fade.
  Menus in surfaces of their own (below) are two popups, and the new one has no picture until the
  compositor has told it its size: ours, told that the old one goes at once, draws no frame
  between them, for 50 ms at most
  (`desktop/compositor/src/replaced.rs`, T2931).
- **A page that goes takes its overlays with it, at once.** As with any element, an exit plays only
  when the overlay itself is what is removed. A submenu that goes with its menu fades with it.
- **What is drawn over what.** Overlays are drawn in the order they opened, so a menu that fades is
  under the dialog, or the second context menu, that opened after it.
- **What it is placed against.** A leaving overlay goes on following its anchor, and stays where it
  was once the anchor is gone. A select's anchor is the place of its chosen row, which the choice
  itself changes, so it is there only while the list is open: the list fades where it was (the
  owner, 2026-12-23, T760: "let's not move the menu before it closes").
- **Reduced motion:** the fade alone, in place.
- **In a surface of its own** (below) the popup closes at once: it holds the pointer and the
  keyboard until it is destroyed, so keeping it to fade would swallow the next press. Our compositor
  shows its last picture leaving by the same exit (T769, `crates/backend-rune/src/popup_exit.rs`), by
  the same rules: only an overlay with an exit, and not one that another replaces or that goes with
  its page. On another compositor, and on macOS, it goes at once.

Checked by `packages/components/test/menu_exit.py`, and `os.surface.exit` for a surface of its own.

## How the components use them

- Every row of a menu, context menu, submenu or menu bar menu is a regular control's height and
  text (24 pt, 13 / 18; `MENU_SIZE` in `menu-entry.ts`; the owner, 2026-12-18, T125). A select's
  rows are its trigger's size, so that the chosen row lies over the trigger with its text in the
  same place and the same size.
- Menu: the trigger opens it with a press, or Space, which chooses the first item that can be
  chosen (so does a screen reader's press); a press of the pointer chooses none. Return is the
  window's default button's, as on any button, and the arrows do not open it.
  `{anchor: trigger, side: bottom, align: start, gap: 2, modal, fit}`.
- One gesture (T137), for a menu button, a menu bar's titles and a select: the pointer's press
  opens the menu at once (not its release), and while the button is held the menu follows the
  pointer as if it were over it: rows light, submenus open after their delay, the safe triangle
  holds, and in a menu bar another title's menu opens in its place. The release chooses the
  item under it (at any level; not an item with a submenu); on the menu but on no item, back on
  the trigger, or within 4 pt of the press (a click, however long), the menu stays open for the
  pointer and the keys; anywhere else it closes. How: the trigger keeps the press (`onTrack`,
  which `pressable` passes on), because the renderer ends a held press when a modal opens; so the
  menu is not modal while the button is held and turns modal on the release if it stays open,
  and the trigger hands it the press's moves and release in window points (its drawn rect at the
  press plus the travel), which it checks against its rows' drawn rects. A menu button's trigger
  is wrapped in a box that is measured for this. Not yet for a context menu: it opens on the
  secondary button's release, and following a held secondary press needs a track of that button.
- Submenu: `{anchor: a line along its item's top, as wide as the menu, side: end, align: start,
  gap: -4, fit}`: its first row on its item, the submenu 4 pt over the menu's edge (the owner,
  2026-12-21, T337, settled in the canvas's Dropdowns page; it replaced the point of space between
  the two surfaces the owner asked for on 2026-12-18, T125; AppKit lays it 5 pt over the menu's
  edge, measured in the macOS test VM). The safe triangle (T141): the triangle from the pointer's last accepted point to the
  submenu's two near corners, on whichever side it opened, is a safe zone. While the pointer
  crosses other rows (the gap included) and each move of at least 4 pt stays in it, the apex
  moves up, nothing else lights and the submenu stays; a move out of it hands the highlight to
  the row under the pointer at once, and a pointer that stops over a row inside it hands it over
  after 450 ms (`SUBMENU_GRACE_MS`; AppKit closed its submenu 420 to 500 ms after the pointer
  left the item when slow or stopped, measured in the macOS test VM). Each nested submenu has
  its own triangle. With no submenu open a row lights at once, as before. It is built from the
  menu surface's pointer moves in window points and `native.rect` of the submenu's surface.
- Menu bar (`MenuBar`): each title opens its menu as a Menu does. While one is open, the
  pointer on another title opens that one at once in its place, with no press, and Left and
  Right (when the highlighted item has no submenu to go into, or from inside a submenu for
  Right) move to the menu before or after, wrapping, with the first item highlighted, as in
  AppKit; a press on the open menu's title closes it; with none open, the pointer over the
  titles opens nothing. The open menu is modal, so the titles under it take no input: while it is
  open, a transparent live area the size of each title (read with `native.rect` before the menu
  opens) is laid over it, as an overlay inside the menu's own overlay (`{anchor: the title,
  side: bottom, gap: -its height, margin: 0}`), and those areas hear the pointer and the press.
  A press on a title, a drag into its menu and a release on an item (choosing with one press, as
  AppKit allows) is not built: a press opens on its release today, and a pointer held down is
  captured by the title, which the modal menu then covers.
- Select: over its trigger, as AppKit's pop-up button: a zero-size point inside the trigger, there
  while the list is open, at the place where the chosen row's top-start corner must go, is the
  anchor, with `side: end, align: start, gap: 0`; the list then has the chosen row over the
  trigger, its label exactly on the trigger's label, and is as wide as the trigger plus the room to
  line the labels up. Near the window's top or bottom edge it shifts to stay 8 pt inside, and the chosen row is then no
  longer over the trigger, as AppKit moves a pop-up menu onto the screen. A list longer than the
  room starts at the room's top, scrolled so that the chosen row is still over the trigger where
  there is that much to scroll ("A menu longer than its room"). The placement below the trigger was put to the
  owner beside it and is gone (T125: "The select should be over the trigger, like on macOS").
- Context menu: `{at: pointer, side: end, align: start, modal, restore: false}`; for a list's rows, asked
  for by the keyboard: `{anchor: the row, side: bottom, align: start, gap: 2, modal, restore: false}`.
- Popover: `{anchor, side: bottom, gap: 4, modal}`, closed by a press outside or Escape.
- Tooltip: `{anchor, side: top, align: center, gap: 2, passive}`, opened by the component after
  700 ms of rest (at once within 400 ms of another closing). A regular control's height, corner,
  text and side padding (24 pt for one line, radius 9, 13 / 18, 8 pt); a shortcut's key caps keep
  their 16 pt. The whole of a text drawn cut (`CutTextTooltip`) is `{at: the text's bottom start,
  side: bottom, align: start, gap: 2, passive}`, after the same rest.
- Dialog: no anchor; a full-window scrim with `{modal, outside: false}`; Return presses the
  default button (`default_action`); Escape sends `dismiss`, which the dialog answers as Cancel.
  Assistive technology is told of the panel alone, with its name and as modal: a modal overlay with
  no role and no name of its own is left out when a `dialog` is directly in it (T2476).
- Menu items track the pointer and the arrow keys in React: each change is a round trip (an
  event in, a `highlighted` state out), within a frame on the machines measured.

In a canvas preview (`<Preview>`), an overlay shown open is not modal, so the canvas's own
controls keep working; a dialog draws in place, over its stage.

## A menu longer than its room

A menu, a submenu, a context menu, a menu bar's menu and a select's list are never longer than
the window leaves them (8 pt from its edges) or, in a surface of their own, the screen. What does
not fit scrolls (T1543). One that fits takes no scroll, and nothing about it changes.

- The wheel and two fingers scroll it. It does not bounce at an end, and nothing is passed on to
  what lies under it.
- An end with more shows a chevron in a strip of its own, a row high (the row's height, so that a
  strip is as easy to rest on as an item). The rows there are masked out, so the menu's own ground
  is under the chevron; the mask is that size in every frame, and it and the chevron come in by
  their opacity over a row's height of scrolling. The list scrolls on while the
  pointer rests on the strip, at 400 pt a second (`SCROLL_SPEED`: about seventeen rows, quick
  enough to cross a long list and slow enough to stop on a name). A press or a release there
  chooses nothing.
- The strip is there from half a row short of the end, when its chevron is at least half drawn.
  Nearer the end than that, the row showing there is the pointer's: it lights and a press chooses
  it. A scroll that a resting pointer started goes on to the very end.
- While two fingers are on the trackpad, nothing scrolls by itself, however long they rest. A
  pointer on a strip starts the list once they lift, unless the lift threw it: then it glides as
  any list does. A mouse wheel has no fingers, and the strip under the pointer takes over at once.
  (AppKit's menu was not measured on this: it is our choice.)
- The arrows, Home, End and typing a name bring the highlighted row into view, clear of the
  strips.
- A submenu closes when its item leaves the view.
- A select opens with the chosen row in view: over its trigger in the window. In a surface of its
  own the screen's room is not known when it is placed, so it is only in view.

The core owns the position (a scroll area with `endStrips`); React only asks. A popup's runtime does not
hear what is asked of the window's, so what is asked of an area in a popup is run on that popup's
own `Tx` (`popups.rs`, `route`).

## Rune mapping (in `crates/backend-rune/src/overlay.rs`)

The root of the window carries an overlay target; a node with `overlay` is portalled into it
from where it stands (`El::portal`), so it keeps its logical owner. `anchor` maps to
`anchored(key, side, align, gap)` (or `anchored_fit`) with `anchored_margin`; `at` to a
zero-size stub at the point used as the anchor; `modal` to `modal_tx` (focus trap, inert
background, Escape and, with `outside`, an outside press send `dismiss`);
`restore` to `focus_return(anchor)`; `passive` to `inert`; `context` to `on_secondary_press`.
Each overlay takes a number as it opens, its `paint_order`, which a leaving element keeps; in a
commit that opens a menu, or removes a page with an overlay in it, the layer sets
`child_exit_motion` to no time.

## In a surface of its own (T535, behind a switch)

An anchored overlay (a menu, a select's list, a context menu, a submenu) can be drawn in a
surface of its own and leave its window, as on macOS: an xdg popup on Wayland, a child panel on
macOS. The design is [proposals/overlay-surfaces.md](proposals/overlay-surfaces.md). Nothing
changes for a component or an app.

- It is built in by default (the backend's `overlay-surfaces` feature) and turned on at run time
  with `KIT_OVERLAY_SURFACES=1`. Without the switch, every overlay is drawn in its window, as
  above.
- **Its material** is our compositor's blur, told per popup (the design, section 8): the menu
  paints its translucent tint over it, and its opaque form wherever no one draws it.
- **A popup's runtime** is given what a window's is (`platform::popup_settings`): without it a
  menu's content faded in, a flick in a list stopped at the lift, and on macOS its letters would be
  smoothed by other rules than its window's.
- Not in the image yet: its element builds the module without default features, so the popup
  path reaches the image by a change of that element when the switch's default changes.
- Dialogs and their scrim stay in the window. The default waits for the list in the design's
  section 16.
- **What a popup can hold.** A popup's content runs in a runtime of its own, which reaches the
  window's state only while that is lent to it: in an event or a frame of the popup, and not in the
  layout of the window that would open it. A text field's handlers ask for that state as the popup
  is measured (its text, the focus it takes), so a popup whose content has one, or has what hears
  of the focus, opens at the window's next poll, with the state lent (popups.rs,
  `needs_state`). So a popover holds fields, secure ones too, whether they are there as it opens or
  arrive later (T2043). A handler of another kind that a layout calls has to be named there. What
  takes the focus while the popup is measured is not the popup: neither that focus nor its loss as
  the popup takes the content is told to the app (`popups::is_focus_told`).
- **What the app asks of a popup.** The window's tree has the popup's elements, its runtime draws
  them: what the app asks to be done to a node in an overlay that has a popup (`Tx::focus`, a
  password's `focus()`, `focusFirst`, a scroll, a reveal, an edit) is held and done on the popup's own
  (popups.rs, `route`), once that is open (T2217). The last request for the focus wins, and one for
  a popup that is gone is dropped, with "nothing found" for one that waits for an answer. A blur
  takes the focus from the window and from each popup, and opens none. What only asks
  (`focusPlace`, `presentedIn`) is still answered from the window, which finds nothing of a
  popup's there: a menu's choice waits for the place of its row as its sign that a frame is drawn
  (`native.afterDrawn`), and answered by the popup it ran at another time, and what it copied was
  lost.
- **macOS and X11.** Popups in surfaces of their own are built for them and read, not run: the
  checks of this file run on Wayland.

Its price, from the press to the menu's first frame, against the same menu drawn in the window
(medians, our compositor, remote run 20261223-003630-0c11):

- CPU painter: 32.0 against 23.8 ms. The press reaches the view in the same time (19.7 against
  20.3 ms). The gap is after the view: the surface's creation, its configure round trip and a
  new surface's first paint, about 8 ms.
- Software GPU (lavapipe): 52.9 against 26.3 ms. After the view, the same price, larger: 12.8
  against 4.8 ms. Before the view, about 18 ms more that was not found. It was not the window's
  frames (each under 1 ms in that span) and not the window taking the keyboard back (with the
  window refocused first it stays). No one uses lavapipe; the figure that decides is a real
  GPU's.

With our compositor's blur behind the menu against its opaque form (hosted run gh-51762719137,
medians of 20): CPU painter 22.2 against 22.1 ms, software GPU (lavapipe) 25.0 against 24.6 ms.

Its limits today:

- Our compositor, since T583: the press that closes a menu reaches no window, and the keyboard
  stays on the menu's window (D63). A second press on another window moves the press and the
  keyboard there. The checks hold both, with no second press.
- macOS, until T621: the press that dismisses a menu reaches what is under it (the desktop, another
  window), and Command-W with a popup menu open does not reach the window. Drawn in its window,
  a menu can never take a press outside it, which is one more reason for the surface path.
- Another compositor: a popup dismissed because another app took over can leave the window
  drawn active until its next keyboard event. The window's look follows the keyboard's enter
  and leave, which the renderer reports, and not the toplevel's activated state, which it does
  not (a task of its own, after T535).

## The system's own menus on macOS (T624)

On macOS, Menu, ContextMenu and Select show the system's menu instead of drawing one (the owner's
choice of 2026-12-23, T624): `menuList.tsx` sends its entries as data (docs/protocol.md, "A menu
shown by the system"). Nothing changes for an app.

The canvas draws ours on a Mac too, and so does any app started with `KIT_SYSTEM_MENUS=0`.
[proposals/system-menus.md](proposals/system-menus.md) says what differs from ours.

## Not built yet

- An overlay in a surface of its own by default (above).
- Highlight tracking in the core (`highlight: "pointer+keys"` on a menu or listbox, with the
  `highlighted` state set without a round trip). Today React tracks it.
- `over` as a side of its own (placing a descendant of the popup over the anchor, read from the
  popup's layout in the same pass). The select's over placement works around it with the point
  inside the trigger, which assumes rows of the trigger's height.
- Near the window's end edge, the over placement flips to the start of its point rather than
  shifting.
