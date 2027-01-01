# Components

The generic components of the reference app, described for our framework: what each is for, its parts, variants and sizes, every state and how it looks (in the tokens of [tokens.md](tokens.md)), its behaviour, its accessibility, and what the reference leans on for that behaviour, which in our framework the core must provide. Everything here is written in our words; no code was taken.

Components are ordered by how much the others depend on them. The proposed build order is at the end, with the core primitives each step needs. What the reference lacks and a desktop library needs is listed in [inventory.md](inventory.md).

**The headless library.** The reference builds its behaviour on Base UI (an unstyled React component library, MIT), plus browser features: keyboard focus and `:focus-visible`, `inert`, the top layer, resize observation, drag and drop data, the clipboard. Base UI supplies, per component, the state machine, keyboard handling, focus management, dismissal, anchored positioning with collision handling, portals, the open and close lifecycle that lets exit animations play, and the ARIA wiring. The reference adds a little of its own: focus restoration across nested popups, a shared overlay root per window, and a convention that keeps a leaving overlay alive until its exit transition ends. In our framework all of that is the core's (spec 13, section 8), so that React, Rust and agents get the same behaviour.

---

## 0. Foundations

### 0.1 Row and Column

**For:** the two layout starts every component extends. A row lays children out horizontally, a column vertically; both may shrink below their content's width (a minimum width of 0), so a long word or a wide child never pushes a row wider than its space. Components state only what they add (alignment, gap).

### 0.2 Text

Not a component in the reference (it uses plain text nodes), but every component assumes: the 13 / 16 default, translucent primary ink, no selection unless opted in, on one line, a fade at the end of a text that does not fit (T1626; a file name keeps its end with a cut in the middle), the 0.5 px optical lift for single-line labels in controls.

### 0.3 Icon

**For:** every glyph. Stroke icons on a 24 px grid, drawn at the size the containing component gives (14 px in most controls, 16 px in large ones, 20 px in the drop target, 48 px in empty states) with stroke 1.75 (1 at 48 px), in the current text colour.

- **Filled form:** a closed shape drawn with fill and no stroke, when a solid mark reads better (status marks, a stop square).
- **Translucency:** a translucent icon is drawn opaque and faded as one layer, so overlapping strokes do not darken.
- **Sizing comes from the parent:** in the reference a component sets its icons' size and stroke through a child selector. In ours the component passes an icon size and stroke to its icon slot (gaps.md).
- **Accessibility:** decorative (hidden) unless it is the only content of a control, in which case the control carries the name.

---

## 1. Button base

**For:** the shared behaviour under every pressable control: text buttons, icon buttons, cards, triggers.

- **Anatomy:** one pressable box, a row with its content centred.
- **Look it adds:** the arrow cursor; no outline; a 2 px `focus-ring` on keyboard focus only.
- **States:** disabled takes no input (and the variants fade it); pressed state exposed for toggle buttons; an "open" state when it triggers a popup that is open. A click is seen however short: the pressed look stays at least 80 ms from the press, with no fade, and the action is not held back (the owner, 2026-12-26, T1592). A switch, a checkbox, a radio button, a segment and a sidebar row show their click already and hold nothing.
- **Behaviour:** activates on pointer release inside, Enter and Space; submits a form when typed as submit. When it triggers a popup, the popup's behaviour is merged onto it (open state, the id of what it controls, its handlers): the trigger is any button, not a special component. In the reference this composition is done by cloning the element with extra props; in ours a trigger is a role the core gives an element.
- **Accessibility:** role button; name from its text or its label; description; pressed (for toggles); key shortcuts (the command's shortcut, announced); expanded and controls (when a trigger).
- **Leans on:** the headless button (consistent activation including disabled-but-focusable handling) and the browser's focus-visible heuristic.

## 2. Button

**For:** a labelled action, optionally with an icon.

- **Anatomy:** optional leading icon (14 px), label; gap 6 px; never wraps; may shrink and truncate.
- **Variants:**
  - `light`: no fill at rest; `fill-2` hover, `fill-3` pressed and open. Secondary text, primary on hover and open.
  - `base` (default): `fill-2` at rest, `fill-3` hover, `fill-4` pressed and open. Primary text.
  - `primary`: `inverse` fill with `on-inverse` text; inverse at 80% on hover, 70% pressed and open.
  - `danger`: base's fill with `danger-label` words (`danger-label-pressed` pressed and open): the button of a warning (section 13). Never on Cancel.
- **Sizes:** `compact` 24 px (14 px text, 6 px sides), `regular` 26 px (13 px text, 8 px sides; default), `large` 28 px, `extraLarge` 32 px (14 px text, 12 px sides; dialog actions). Exact paddings in tokens.md.
- **Rounded:** a pill: radius 12 / 14 / 14 / 16 px by size, 10 px sides, gentle continuous corners.
- **States:** rest, hover, pressed, open (looks pressed), keyboard focus (ring), disabled (faded, no hover). No loading state in the reference (see open points).
- **Behaviour and accessibility:** as the button base.
- **Groups:** a button group is a row with 8 px gaps; a toolbar group is a non-shrinking row with 4 px gaps.
- **Joined buttons (ours, not in the reference; T126):** several buttons or icon buttons in one shape (the standard button's fill-2, the control's height and corner), each member its own button and Tab stop, abutting a 1 pt line-2 separator half the control's height, centred, between members only. A member's press fills its own part only (fill-3 in light, fill-2 in dark over the shape: the standalone pressed fill-4), the first and last taking the shape's outer corners; the keyboard ring is inside the member; a disabled member fades its ink only; a member may be a toggle. A separator is not drawn beside a member that is pressed (pointer or Space) or on (a toggle on, its popup open), so a middle member loses both and an end member its one (owner, T157); hidden by ink, its 1 pt column kept, so nothing moves: a column between two members draws the separator when both are at rest, nothing when exactly one is active (pressed, on or open), and the active fill, as tall as the shape, when both are. The press reaches it with `adjacent-active:` (packages/style). `JoinedButtons` in `packages/components/src/button.tsx`.

## 3. Icon button

**For:** an action shown by an icon alone, in toolbars, rows and fields. The most used control in the reference.

- **Anatomy:** one icon; the label is required, names the control and is its default tooltip.
- **Variants:**
  - `light`: secondary icon, primary while pressed or open (T862; the reference: tertiary, secondary on hover).
  - `base` (default): the primary icon at every state, as a text button's label; the fill alone marks pressed, open and on (owner, 2026-12-18, T180: "I still want the icon of icon buttons at rest to be darker. Maybe the same color as the selected icon."). Until then it was secondary at rest, primary while pressed, open or on. Joined buttons' icon members follow. Disabled fades the whole control (40% in light, 65% in dark), so a disabled icon button now matches a disabled text button (both the primary ink faded), and differs from a disabled segment, whose ink turns tertiary with no fade (in a toolbar, light: icon 150, segment 155; dark: icon 166, segment 122).
  - `primary`: `accent` fill, white icon; `accent-hover`, `accent-active`; disabled turns `fill-4` with a secondary icon.
  - `danger`: `danger` icon; `danger` at 10% fill on hover, 15% pressed.
  - All: `fill-2` hover, `fill-3` pressed and open; primary icon colour when open.
- **Sizes:** `tiny` 20 px (14 px icon, 3 px padding, radius 8), `small` 22 px (14, 4, radius 8), `regular` 26 px (14, 6, radius 10; default), `large` 28 px (16, 6), `extraLarge` 32 px (16, 8). Never shrinks.
- **Selected (toggle):** starts one rung up: `fill-2` at rest, `fill-3` hover, `fill-4` pressed and open, primary icon; exposed as pressed.
- **Rounded:** a circle.
- **States:** rest, hover, pressed, open, selected, keyboard focus, disabled.
- **Tooltip:** shows the label after the tooltip delay unless told not to (when the context already names it); closes on press, except where the tooltip is the confirmation (copy).
- **Copy pattern:** a copy icon button writes text to the clipboard and, only once the write succeeds, swaps its icon to a check and its label (and open tooltip) to "Copied" for 1.5 s, the timer restarting on each copy.
- **Accessibility:** role button, name from the label, pressed when a toggle, key shortcuts when bound to a command.

## 4. Tooltip

**For:** the name of an icon-only control, the full text of a truncated label, a validation message on a field, a command's name and shortcut.

- **Anatomy:** a popup with one text span, attached to a trigger.
- **Look:** `surface-1` (dark: `surface-2`), solid text, 0.5 px `line-1` hairline (dark: `line-2`). Ours since T125 (the owner, 2026-12-18): a regular control's height, corner, text and side padding: 24 px for one line, radius 9, 8 px sides, 13 / 18 text (the reference's, kept until then: radius 10, 8 px by 4 px padding, 27 px tall); a shortcut's key caps keep their size. Max width 288 px, balanced line breaks with the box shrunk to its longest line, `shadow-xs`. The text sits 0.5 px high. No animation in or out.
- **Placement:** above the trigger, centred, by default; any side (top, right, bottom, left, inline start and end) and alignment (start, centre, end). 2 px from the trigger. Kept 8 px from the window's sides and bottom, and below the title bar at the top (26 px on macOS with inset traffic lights). Flips and shifts to stay in view. Hidden while its trigger is scrolled out of view.
- **Timing:** opens after 700 ms of hover, closes at once. Once one tooltip has opened, moving to another trigger within 400 ms opens it immediately (a group warm-up shared by the whole window). The popup does not keep itself open when hovered.
- **Other behaviour:** closes when the trigger is pressed (configurable); can be controlled (forced open, as a field's validation message is); can be disabled. A disabled button gets no pointer events, so a wrapper element listens for hover in its place, always present so the button is not re-created when it toggles.
- **Conditional (overflow) tooltip:** a label that truncates fades its last 12 px instead of showing an ellipsis, and offers its full text as a tooltip only while it is actually truncated (re-measured when it resizes).
- **Accessibility:** role tooltip; the trigger is described by it. Opens on keyboard focus as on hover.
- **Leans on:** the headless tooltip (delay groups, hover intent, controlled state), the anchored positioning library inside it (flip, shift, collision padding, hiding when the anchor is clipped), resize observation for overflow detection, and its own DOM measurement of line boxes to shrink the balanced box.

## 5. Keyboard shortcut

**For:** showing a command's key binding, in menus (as text) and in tooltips (as key caps).

- **Text form:** the platform's notation: on macOS the modifier symbols (control, option, shift, command, in that order) then the key; elsewhere "Ctrl", "Alt", "Shift", "Meta" then the key. Multi-stroke chords are separated.
- **Key-cap form:** each key in a cap: 16 px high, at least 16 px wide, 4 px sides, radius 6, `fill-2`, secondary 13 px medium text with line height 1; 2 px between keys of a stroke, 4 px between strokes; inline, centred on the text.
- **Shortcut tooltip:** the title, then the caps, 6 px apart.
- **Accessibility:** the caps are hidden; the group carries the formatted shortcut as its label. Bound controls expose the shortcut as their key-shortcut property.

## 6. Command button and command icon button

**For:** a button or icon button bound to an app command: its title, its shortcut, whether it is enabled, and what it does come from the command.

- **Look:** the button or icon button, with a shortcut tooltip (title and key caps).
- **Contextual variant:** an icon button that also registers its handler for the command while it is mounted and enabled, so the shortcut works only while the control is on screen.
- **Leans on:** the reference's own command registry. In ours, commands and shortcuts are a framework service (see inventory.md); the component is thin.

## 7. Text input

**For:** a single-line field.

- **Anatomy:** one field; no label of its own (the label is required and becomes its accessible name; visible labels are the caller's).
- **Look:** block, full width by default; `surface-2`, solid text, 1 px border, radius 10, 8 px sides; placeholder in secondary (T862).
- **Variants:**
  - `base` (default): `line-0` border; focused, `line-2`.
  - `primary`: as base, with an accent caret.
  - `light`: borderless `fill-2` tint with translucent text at rest; on focus it takes the base look (`surface-2`, solid text, `line-2` border).
  - `danger` (a refused value, below): `danger` border at rest and focused, danger caret; exposed as invalid.
- **Sizes:** `regular` 26 px, `large` 28 px (13 px text), `extraLarge` 32 px (14 px text): the button heights, so fields and buttons line up in a row.
- **Sizing:** fill the width, or grow with the content.
- **States:** rest, hover (no change), focus (border darkens; no ring), disabled (faded), invalid, secret (password).
- **Behaviour:** Enter submits; Escape cancels if a cancel handler is given, otherwise leaves the field, and in both cases stops there (a dialog around it does not also close); optional select-all on focus; optional autofocus; maximum length; a validation message can be attached as a controlled tooltip that describes the field (ours: below).
- **A refused value (ours, `error`; owner, 2026-12-27, T887: "That works. Ship it. And yes, let's use that as the standard component. Same for the tooltip, let's standardize.", after "the red border + yellow outline design doesn't really work"; and 2026-12-28, T1900: "No need to keep a little sign when not focused, just open the tooltip when focused. Otherwise it's good."):** the app gives the reason in words, and one component draws it (`fieldReason.tsx`), the same for this input, the password's, the text area and a name edited in a table's row.
  - The field has a 1 pt `danger` border. With the keyboard, its ring is `danger` at 50%, and the reason is in a bubble 4 pt under it, from the field's side: the tooltip's surface, a 14 pt warning sign and the words, at most 288 pt wide and then on more lines. It lies over what is below, moves nothing and lets presses through. Where the window ends it is above the field.
  - Without the keyboard the border stays, alone. Going back to the field shows the reason again. The pointer resting on the field shows nothing.
  - So several fields can be refused, and one bubble shows. The button that sends stays usable, and a press gives the keyboard to the first field that is refused; the app does that (`native.focusFirst`).
  - The reason goes as the value changes.
  - The red look alone (`isInvalid`) is for a field whose reason has a place of its own, as the locked screen's.
- **Accessibility:** text field role, name from the label, described by the attached message, invalid state, protected for secrets. The reason a value is refused for is the field's description for as long as it is refused, with the keyboard in it or not. One that comes while the field has the keyboard is announced too, and again at each Return that is refused again.
- **Spelling (ours, T317, D216):** checks by default: misspelled words are marked by the platform's checker. A field of one token (an email address, a URL, a user name, a code) turns it off; a field of prose (a subject) may also correct, which until the correcting rule exists marks as checking does. Never in a secret field, whatever it is given. A search field never checks.
- **Leans on:** the browser's text field for everything about editing (caret, selection, input methods, clipboard, undo, spell check). Our core provides text editing (spec 02 and D53: Rune's field on our OS, a hosted native field on macOS).

## 8. Text area

**For:** multi-line entry: messages, descriptions.

- **Anatomy:** the field alone, unframed (the caller's container frames it), or framed: `surface-2`, 1 px `line-0` border, radius 10, 8 px by 6 px padding; the frame turns `line-3` while the field inside has focus.
- **Look:** transparent, borderless, primary text, secondary placeholder (T862); 13 / 16 (`regular` and `large`, the default); 8 px right padding for the scroll bar; no resize grip; horizontal overflow hidden.
- **Variants:** `base`, `primary` (accent caret).
- **Sizing:** grows with its content between a minimum and maximum number of lines (1 and 16 by default), then scrolls; the bounds fall on whole lines.
- **Behaviour:** submit on Enter with Shift+Enter for a new line, or on Mod+Enter, by a user setting; paste can be intercepted (for pasted files and images); maximum length; autofocus.
- **States:** rest, focus (frame darkens), disabled, and a refused text, which looks and reads as a text input's (section 7).
- **Accessibility:** multi-line text field, name from the label.
- **Spelling (ours, T317, D216):** corrects by default: misspelled words are marked by the platform's checker, and a typing slip will be corrected when the correction is near certain (until that rule exists, it only marks). A text area that does not hold prose turns spelling off.
- **Leans on:** the browser's text area and its content-sized field (`field-sizing`), line-height units for the bounds.

## 9. Switch

**For:** an on/off setting that takes effect at once.

- **Anatomy:** a track and a thumb.
- **Look:** track 38 × 20 px pill with gentle continuous corners, `fill-4` when off, `accent` when on; thumb a white 22 × 16 px pill (wider than tall), `shadow-sm`, 2 px from the left when off, 14 px when on.
- **Motion:** track colour and thumb position over 250 ms with a slight overshoot.
- **States:** off, on, hover (no change), pressed (no change), keyboard focus (ring), disabled (faded).
- **Behaviour:** toggles on press and on Space; the label is required (the visible label is the caller's).
- **Accessibility:** role switch, checked state, name.
- **Leans on:** the headless switch (a hidden native checkbox for forms, the checked state machine).

## 10. Popup surface

**For:** the shared look and layout of every list-like popup: menus and selects (and, by extension, comboboxes and context menus).

**Parts:**

- **Backdrop:** a transparent layer over the whole window while the popup is open, which catches the outside press that closes it (and takes the press away from window drag regions underneath).
- **Positioner:** anchors the popup to its trigger in the overlay layer. 2 px from the trigger, 4 px when the popup is above it.
- **Popup:** the material (`bg-material` over `backdrop-material`), 0.5 px `line-1` hairline, radius 12, `shadow-lg`; as wide as its content (optionally at least the trigger's width); at most as tall as the space left in the window, then it scrolls.
- **Scroller:** 4 px top and bottom padding; no scroll bar; the content fades out over 4 px at the edges where it continues (growing to a larger fade as you scroll away from an edge); no rubber-banding unless the content actually overflows, and scrolling never chains to the page behind.
- **Columns:** every row shares four columns: icon, label, shortcut, check. So labels align even when only some rows have icons, and shortcuts align right. Groups keep the shared columns. Ours (the owner, 2026-12-21, T337): the check and a submenu's chevron share one end column, kept only on a row that can be checked or has a submenu, so every shortcut, check and chevron ends at the row's end padding; a row that can be checked draws no shortcut ("the case with checkmark + shorcuts doesn't look good. I don't think we should support both for now.").
- **Group label:** secondary 13 px text (T862), 14 px sides (aligned with item labels), 6 px above, 4 px below.
- **Item row:** 4 px inset from the popup's sides, radius 10, 10 px sides, 5 px above and below an 18 px line (28 px rows), primary 13 px text. Ours (T125, the owner, 2026-12-18): one row size for every menu, context menu, submenu and menu bar menu, a regular control's: 24 px, 4 px above and below the 16 px line; a select's rows are its trigger's size. A row's sides and corner are a control's of that size (T454): 8 px and radius 9 in a menu.
  - **Icon:** 14 px, 8 px before the label. Ours: 8 px before the label (T454, the owner; 9 from T337, 2026-12-21).
  - **Label:** one line, never wraps, 0.5 px optical lift.
  - **Shortcut:** secondary, right-aligned, at least 32 px from the label, optical lift. Ours: the same, in secondary again since T862 (D250); it was lighter still from T125 to then.
  - **Check:** secondary 14 px check mark, 12 px from the shortcut column, for the selected item.
- **Item states:** rest (no fill), highlighted by pointer or keyboard (`fill-2`; never on a disabled item), disabled (faded, skipped by the keyboard), selected (check shown).
- **Motion:** none: the popup appears and disappears at once. It stays mounted until it has fully closed, and the trigger knows whether it is. Ours (the owner, 2026-12-23, T291): "instant entrance, and standard exit", a fade that shrinks to 96% in 0.2 s (T760).

## 11. Menu

**For:** a list of actions opened from a button.

- **Parts:** menu (the state), trigger (any button or icon button), items (the popup), group (a labelled section), item, command item.
- **Item:** optional icon, label, optional shortcut, optional check (shown when selected). Activating it runs its action and closes the menu.
- **Command item:** an item bound to a command: label given, shortcut from the command, action from the command.
- **Alignment:** start of the trigger by default; centre or end.
- **Least width (ours, T2748):** a menu is as wide as its widest row, and never under 160. `minWidth` raises that for one whose rows come and go while it is open, so that it does not change its width; submenus keep their own.
- **Behaviour:**
  - Opens on trigger press, or Enter, Space or Down Arrow on the focused trigger (highlighting the first item), or Up Arrow (the last).
  - Arrow keys move the highlight, Home and End jump, typeahead moves to the next item whose label starts with the typed letters, Enter and Space activate, disabled items are skipped.
  - Hovering highlights; moving off the popup clears the highlight.
  - Escape, an outside press, or Tab closes it.
  - Focus moves into the popup on open and returns on close (see Focus restoration below).
- **Accessibility:** trigger has a menu pop-up, expanded, controls; popup role menu; items role menu item, disabled; a group's label describes each of its rows (no group element between: VoiceOver's press does not reach a row in one, T1058, T1912).
- **Switch row (ours, T1897; the owner, 2026-12-28: "Let's have a toggle like macOS to turn on/off"):** a row whose label, heavier, heads what stands below it, with a switch at its end. A press, Space or Return turns it and the menu stays open; the pointer does not light it; for assistive tools it is a switch with its state. Rows right under it without an icon begin where its label does, up to the next separator. It has no icon, shortcut, check or submenu. The system's menu on macOS shows it as a checked item.
- **Row detail (ours, T2224):** a few faint words or a figure at a row's end, before its check ("Connecting…", "70%"); it is the row's description for assistive tools. The system's menu on macOS does not draw it. A checked row that opens a submenu draws the check before the chevron. A disabled line that warns (`isWarning`) is drawn at full strength.
- **Submenus (ours):** open 200 ms after their item is highlighted, their first row on the item, 4 px over the menu's edge (the owner, 2026-12-21, T337, replacing T125's 1 px of space; AppKit overlaps 5 px).
- **Menu bar (ours, T125):** a row of titles each opening its menu. While one is open, the pointer on another title opens that menu in its place with no press, and Left and Right move to the menu before or after, as on a Mac; a press on the open menu's title closes it; with none open, the pointer over the titles opens nothing.
- **Not in the reference:** separators, submenus, checkbox and radio items, a context menu (the reference uses the operating system's native context menu). A desktop library needs them (inventory.md).

## 12. Select

**For:** choosing one value from a list.

- **Parts:** select (value, label, selected label), trigger, group, item.
- **Trigger:** a Button (any variant, size, pill) showing the selected label (truncated) and a 16 px chevron-down (stroke 1.8, 0.5 px low), 4 px apart. Optionally with a tooltip (the label by default).
- **Popup:** in the reference, the popup surface, aligned to the trigger's end, below it. Ours (T125, the owner, 2026-12-18: "The select should be over the trigger, like on macOS"): over the trigger, as a macOS pop-up button, the chosen row over the trigger with its label exactly on the trigger's label, the rows the trigger's height and text, shifted to stay in the window near its edges.
- **Item:** label and a check on the selected one.
- **Behaviour:** as the menu for opening, arrows, Home, End, typeahead and dismissal; Enter, Space or press selects and closes; the selected item is highlighted when the list opens. Typeahead also works on the closed, focused trigger.
- **States:** the trigger's (rest, hover, pressed, open, focus, disabled); items as the popup surface.
- **Accessibility:** trigger is a combo-box-like button with a list-box pop-up, expanded, its accessible name the label; popup role list box; items role option, selected.
- **Leans on:** the headless select (value state, typeahead, hidden native select for forms).

## 13. Dialog

**For:** a modal question or form that blocks the window until answered.

- **Parts:** dialog, wide dialog, bare dialog (no chrome, for previews), title, description, body, error, actions, cancel button, OK and cancel buttons.
- **Scrim:** `scrim` over the window.
- **Popup:** centred in the window; `surface-1` (dark: `surface-2`) with solid text; 0.5 px `line-2` border; radius 20; `shadow-dialog`; 384 px wide (wide: 512), never wider than the window less 32 px; 20 px on every side (T454).
- **Title:** 20 / 28 semibold, one line, cut at its end if too long (never wrapped). **Description:** secondary 13 on a line of 19, 10 px below (the line and the gaps round it: T1612, the owner, 2026-12-28, "Go for 19."). **Body:** a column 12 px below, 12 px gaps. **Error:** danger 13 px, announced. **Actions:** a right-aligned row 20 px below, 8 px gaps, large buttons (24 px in a dialog of `size="regular"`): Cancel (`base`) then OK (`primary`, the inverse); labels default to "Cancel" and "OK"; either can be disabled.
- **Which button is the main one** (the owner, 2027-01-01, T3097; it replaces a destructive dialog that made Cancel its default): the button that does what the dialog is about is `primary` and the default, and Return presses it. **Cancel is never the default and never drawn as the main button**, in any dialog or row of buttons; Escape presses it. Where the main button loses something, the dialog says so with `loss`, and either way a first click in a window behind does not run it (D213):
  - `loss="chosen"`: the person asked for it by name (Empty the Trash, Remove, Force Quit, Forget, Unlink) and the dialog only confirms it. The button stays `primary` and the default, as the Mac's guidelines say, and is not red.
  - `loss="warned"`: they did not ask for the loss (a save that would replace a file, an app closed to be updated, lines pasted into a terminal that may run, a question that comes by itself). No button is the default: Return does nothing, the focus rests on the buttons' row, and the button is `danger`, red words on the base fill. With no Cancel it is the same, and Escape presses the one button.
  - Whether a warning should highlight its button after all is still open (T2938); the other answer is one line in `dialog.tsx`.
  - Held by `test/dialog-buttons.test.mjs`, `test/dialog_choice.py` and `test/dialog_unasked.py`; the two kinds side by side are the canvas's "Dialog: what the main button loses".
- **A question that comes by itself** (ours, T2538): `isUnasked` holds its buttons, Return and Escape until it has been in sight for half a second, so that a press or a key on its way as it came does nothing. `hasNoDefaultButton`: no button looks like the default or is told as one, Return does nothing, Escape cancels, and the focus rests on the buttons' row, which shows no ring and presses nothing. Held by `test/dialog_unasked.py`.
- **A second choice** (ours, T1664): at the left end of the actions, Cancel and the default together at the right, as in "Don't Save … Cancel, Save". In a row too narrow for the three it has a line of its own above, at the left. Keep its label short, about what fits on one line in German: a longer one is cut at its end, and only its accessible name is whole. Cancel and the default take a line of their own together, and stack only when the two alone do not fit (T1677). A `base` button, also beside one that loses something, and never the default: it has no key but its place in the Tab order (second choice, Cancel, default), and the focus at the opening stays where it is without it. Held by `test/dialog_choice.py`.
- **A low window** (ours, T860): the panel is never taller than the window less 16 px above and below. The title and the actions keep their places; the description and the body between them scroll as one, with the overlay scroll bar, and fade at an end where there is more (none at rest at an end, so a dialog that fits has no fade). A control the keyboard reaches, or that asks for the focus at the opening, comes into view. Else the dialog opens at its first line, and if the control that would get the focus is out of view there (below a long text, or the chosen option of many), the scrolling part has the focus, with the shared ring inside its edges after a key: Space scrolls, Tab goes to the control. With the focus on one of the actions, the arrows, Page keys, Home and End scroll that part, and nothing behind the dialog; Space presses the action. Held by `test/dialog_height.py`.
- **Two guidelines** (the owner, 2026-12-21, T286: "in dialogs (not small popovers), let's use the large controls. Also, let's have the title stay on one line (fixed), and let's have the variable part (e.g. file name) be in the description."):
  - **Large controls.** Every control in a dialog that is given no size is large (28 pt, 13 pt text): the dialog's own buttons and whatever an app puts in its body (fields, selects, checkboxes, radio groups, segmented controls, switches' rows, sliders, text areas, further buttons). A size written on a control wins. A dialog may ask for the regular size for all of it, its own buttons included, with `size="regular"` (T2953; the owner, 2026-12-31, of the dialog that adds an environment: "use regular size controls"); large stays the default. A popover keeps the regular size, a popover opened from inside a dialog too; menus, toolbars and a window's content are unchanged. In code: one context for the size a control takes when given none (`ControlSizeContext`, `scale.ts`), set by the dialog to large or to its `size`, by a toolbar to the window's toolbar size and by a popover back to regular.
  - **A fixed title, the variable in the description.** The title is a short fixed phrase with no variable in it (no file name, count or person), so that it is the same length in every use and translates as one message; what is acted on goes in the description. The title is one line: an app that passes one too long sees it cut at its end, and the whole title is still the dialog's accessible name. Ours, before and after:

    | Before (title) | After (title / description) |
    | --- | --- |
    | Move “Quarterly report” to the Trash? | Move to Trash? / “Quarterly report” will be moved to the Trash. You can restore it until the Trash is emptied. |
    | Delete “Report”? (description: This cannot be undone.) | Delete File? / “Report” will be deleted. You can't undo this. |
    | Delete 3 tasks? | Delete Tasks? / 3 tasks will be deleted. |

    Titles that were fixed already: Rename, New Task. Held by `test/dialogs.py` (behaviour part `dialogs`); judged in the canvas's "Dialog: large controls, a fixed title".
- **Motion:** in: 150 ms ease-out from 98% scale and transparent; out: 120 ms ease-in back to them. Scrim: 140 ms in, 120 ms out. The leaving dialog stays on screen (inert) until its transition ends, even though its owner has already removed it.
- **Behaviour:**
  - Always modal and always controlled: Escape, an outside press or Cancel asks the owner to close (unless dismissal is disabled, for example while saving); the owner closes it.
  - Focus is trapped inside; the window's commands are off, by key, menu and button, but for what is handled inside it, the edits in its fields, and Quit, Hide, Minimize and Zoom (the dialog is a modal command scope; `docs/commands.md`, "A dialog"; held by `test/dialog_commands.py`).
  - Initial focus is the first focusable element, or the OK button when asked (without a focus ring).
  - On close, focus returns to what had it before.
- **Accessibility:** role dialog, modal; labelled by the title, described by the description; errors role alert; the bare dialog takes an explicit label.
- **Leans on:** the headless dialog (focus trap, initial focus, dismissal, scroll lock, inert outside, open and close lifecycle with starting and ending style states), and the reference's own exit retention and command scopes.

## 14. Focus restoration (a behaviour, not a component)

Shared by menus, selects and dialogs. When a popup closes, focus goes back to the element that had it when the popup opened. If that element was itself inside a menu or list box (a dialog opened from a menu item), it goes to that menu's trigger instead, since the menu is gone. It is not restored if the user has meanwhile moved focus somewhere else, or if the element has left the screen. It is restored without scrolling and without showing the focus ring. In our framework this is part of the core's focus scopes.

## 15. Collapsible

**For:** a section that shows and hides its content (disclosure).

- **Parts:** root (open state), trigger, panel. Unstyled: callers style trigger and panel to suit.
- **Behaviour:** the trigger toggles; the panel is removed from the accessibility tree and from focus order when closed. The headless library can animate the panel's height; the reference does not use it in the core.
- **Accessibility:** trigger with expanded and controls; panel region.

## 16. Text link

**For:** an inline link in text.

- **Look:** primary text, underlined (the font's own underline position: the renderer takes no
  offset); the secondary ink while pressed; no change under the pointer, only the hand cursor. No
  visited state. This section said "secondary on hover" until 2026-12-18; that is against the
  owner's rule that nothing changes on hover (D63; the exceptions are a sidebar row's disclosure
  button, a menu item's highlight and switching menus in the menu bar), so it was taken out. The
  secondary ink under the pointer is kept as a compare in the canvas entry "Text: inline runs"
  (knob `linkHover`) for the owner to confirm.
- **Focus:** from the keyboard only, the one focus ring's colour and width, around each line of
  the link's words: 2 pt beyond the glyphs on each side, 1 pt above and below, 4 pt corners (where
  the renderer draws a range's ring; a ring flush with the glyphs would cut the descenders).
- **Where:** a run of the sentence around it, wrapping and truncating with it
  (`packages/components/src/link.tsx`, `docs/proposals/inline-text.md`).
- **Accessibility:** role link, its words as its name, a child of the paragraph's text node.

## 17. Banner

**For:** a persistent notice across the top of a panel (for example, that something needs attention), with actions.

- **Anatomy:** a row filling the bar's height: optional icon (14 px, 1 px gap), message (fills, truncates, optical lift, 8 px before the actions), then buttons; 4 px gaps; 13 px left padding (so the icon aligns with the first tab icon below), 5 px right.
- **Look:** `notice-fill` background, 0.5 px `notice-line` rules top and bottom, `notice-text` 14 px text.
- **Dismiss:** a base icon button with a cross, labelled "Dismiss".
- **Not in the reference:** other tones (info, danger, success). A library needs them.

## 18. Card (action card)

**For:** a large pressable tile offering an action, with an icon, a title and a description (empty-state suggestions, onboarding choices).

- **Look:** `fill-1` at rest, `fill-2` hover, `fill-3` pressed, 150 ms colour transition; radius 12; padding 12; icon 16 px secondary in a 20 px line box; label primary 14 px medium; description secondary 13 px, line height 1.375; label and description 2 px apart; text left-aligned.
- **Responsive:** stacks the icon above the text when the card is narrow, and sets them side by side once the card is at least 320 px wide (by the card's own width, not the window's).
- **Accessibility:** a button whose name is the label; the icon hidden.

## 19. Empty state

**For:** what a list or panel shows when it has nothing.

- **Look:** a centred column filling its container, 24 px by 40 px padding, 12 px gap; a 48 px icon in secondary, stroke 1; secondary 14 px text, centred (T862; the reference: tertiary, the icon at 65%).
- **Accessibility:** a polite live region announced as a whole, so the change to empty is read.

## 20. Spinner and loading indicators

- **Spinner** (`Spinner`, T1609, the owner's choice of four designs): a whole ring at 20% and an arc of 115 degrees with round ends, one turn in 0.96 s at an even speed, the pointer's ring without its disc. 12, 16 (the default), 20 or 32 pt, the line heavier where it is small. In the color of the text around it, or the accent; over a window that does not answer, 32 pt in white on the window dimmed to 65%. It appears 0.3 s after it is asked for, so that something quick shows none. With reduced motion the arc fades in place every 2 s. A design with a soft tail (a comet) was liked for its look and not taken; its drawing is kept on the branch `kit/t1609-spinner`, commit f4269da57.
- **Shimmer text:** text whose fill is swept by a lighter band (40% of the ink) every 1.4 s; plain text under reduced motion.
- **Activity dots:** dots that pulse in a wave (opacity 15% to 82%, 650 ms, staggered); still under reduced motion.
- **Accessibility:** a busy or status label on the container; the animation itself hidden.
- **A share** (`value`, 0 to 1, T1925): the same ring fills from twelve o'clock, clockwise. It moves to a new share as the progress bar does; a share that goes down is set at once; done closes the ring, and short of done a small gap stays open. With `value` undefined the arc turns, and it goes from one to the other and back as one movement. A screen reader hears a status while the total is not known and a progress bar in whole percents (to the nearest; 100 only when done) while it is, read when asked for and not announced at each percent. `isImmediate` leaves out the 0.3 s wait, only where the ring takes the place of what was just pressed.
- **Ring or bar.** The ring stands where a control or an icon would: in a row, in the place of the button that started the work, with any words beside it. The bar is for work that has a line of its own, with room to read how far it is: a copy, an installation that fills a dialog. Show one of them for one piece of work, not both. Keep the same spinner mounted through all its phases (preparing, downloading, installing), and change only `value`. On a selected row use the `text` tone: the accent cannot be seen on the accent.

## 20a. Progress bar

A 6 pt capsule in fill-3, filled with the accent from its start (`ProgressBar`, T804). It takes a label and a share from 0 to 1, or no share while the total is not known. The words beside it are the app's.

- A share greater than none shows at least a round end.
- The fill goes on a straight line to each new share, over about the time between the last two (0.2 to 2 s), one update behind and never past what was measured. Done takes 0.2 s; a share that goes down is set at once.
- Total not known: segments cross a tinted track, the next coming in as one goes out. With reduced motion the tinted track stands alone, and a share is set at once.

## 21. Image and image preview

**For:** showing an image that may still be loading, and opening it larger.

- **Image:** fills its box, cropped to cover. While the full image loads, a small preview (a low-resolution copy) is shown in its place; with neither yet, a centred secondary spinner labelled "Processing image".
- **Preview:** a bare dialog (scrim, no chrome) holding the image at its natural size, at most 90% of the window's width and height, radius 12. An opaque image gets a 2 px `line-1` frame drawn inside its edge; a transparent one does not (the frame would float around nothing).
- **Accessibility:** the image's alternative text; the preview dialog labelled.
- **Leans on:** the browser's image element (decoding, natural size, object URLs for the preview).

## 22. File drop zone

**For:** an area that accepts files dragged in from outside.

- **Look while files are dragged over it:** a veil over the area below its header (inset given by the caller): `surface-1` at 85% with a 12 px blur, 8 px padding, lower corners radius 12; inside, a frame with a 2 px dashed `accent` border, radius 8, centring a 20 px paperclip icon and the line "Drop files to attach" (primary 14 px), 10 px apart.
- **Behaviour:** appears only for drags that carry files; counts enters and leaves so moving over children does not flicker it; shows a copy cursor; on drop hands over the files; disabled ignores drags.
- **Accessibility:** none in the reference: a drop zone needs a keyboard and screen-reader alternative (a file picker button); see open points.
- **Leans on:** the browser's drag and drop events and data transfer. In ours: a drag and drop primitive in the core, including drags from other apps (spec 13 lists it as a gap of the proofs).

## 23. Patterns outside the core, worth taking

These are built in the reference's feature code from the same parts, generically enough to become components:

- **Popover:** a floating panel anchored to a trigger, with the `shadow-floating` lift, radius 14, opaque `surface-1`; in one place it morphs its size and corner shape between a collapsed pill and an expanded panel over 300 ms.
- **Combobox list:** a search field above a bordered, virtualised list (8 rows of 28 px visible), with highlighted (`fill-2`) and selected (`fill-3`) rows, inline loading, error with retry, and empty messages.
- **Option list (single choice):** full-width option rows with a transparent border, accent-tinted on hover (`accent` at 20%; dark 40%) and press (30%; dark 60%).
- **Toolbar and tab bar:** frosted rows that content scrolls under, 5 px padding, 4 px gaps; the tab strip scrolls horizontally with edge fades and no scroll bar. Ours, a window's toolbar (T126): 8 pt above and below its controls and between the last one and the window's end edge (the bar is the controls' height + 16: 44 pt with large controls), and 8 between its items (T454); tables fill their content area with no outer margin, the header edge to edge (`table.tsx`). The title in the toolbar (T166, T212): 13 pt semibold, with a subtitle under it in secondary ink (T862), 11 pt on a 14 pt line; 6 pt from the title's baseline to the subtitle's cap height, which is the two lines one under the other with no margin. The sizes are the owner's choice among twelve options (four gaps by three subtitle sizes), 2026-12-21; the gap was 4 pt then, as macOS draws its own pair (13 pt bold over 11 pt; measured), and the owner asked for 2 pt more on 2026-12-23, seeing it in Preview's window (T667). The pair is centred on the controls' line; the title alone does not move. Checked from the pixels by `test/toolbar_title.py` (behaviour part `desktop`).
- **Table (ours; `table.tsx`):** a pressed column header hides the separators on both of its sides for as long as it is pressed, as joined buttons do (owner, T191; `adjacent-active:`, the separators sit between the header cells), its 1 pt column kept, so nothing moves; a header that does not sort takes no press. A column may be resizable (`isResizable`, with `minWidth` and `maxWidth`; the table's `onColumnResize`): the separator at its end is dragged in a 7 pt zone with the column-resize cursor, the columns after it move, a flexible column takes the rest and keeps its minimum (its title and sort mark), and the app holds the widths (the table stores none; the rows follow through `bind`, not a render). Every cell's text is in the primary ink (owner, 2026-12-22, T523: "Let's have the table content text be white, not grey"; the lighter columns of T191 are gone). The icon column may draw its icons filled (`isIconFilled`, T521): each glyph's filled twin in the outline's 16 pt box and ink, a glyph with no twin keeping its outline; and give each row's icon a tone at rest (`iconTone`: primary, secondary by default, or the accent; T523), which the accent selection replaces with its ink and the tint with the primary ink, and a gray fill keeps (test/row-icon-ink.mjs); a disabled row's icon is dimmed with its text, whatever its tone (T1150), and its picture is at half strength. A row whose item is not there now (`isAbsent`, T772: an app that was removed and whose data was kept) is between the two: paler text and icon and a picture at half strength, at rest and selected, and used as any other. The rows have an 8 pt inset above the first and below the last, inside the scrolling content (owner, T523: "a little bit of y padding", then "More y padding."); the scroll bar's track keeps its ends. A row may show a picture in its icon's place (`picture`, T642): fitted whole in the icon's 16 pt box at its own shape, centered, with its own colors on every selection, a 3 pt corner and a `line-2` hairline at that shape (owner, 2026-12-23: "yes for the outlined look for images"), the row's height and its text unmoved. An app's icon is no picture: the column's `app` names the row's app, and its icon is drawn as everywhere else (T2337; app-icons.md). Icons and pictures stay 16 pt (owner, the same day, asked about 18 and 20: "Let's keep 16 for now."). Their box begins where a cell's text does, under the start of the heading, and the name 8 pt after it (owner, 2026-12-26, T1133: "in the Name column, it doesn't really look aligned with the icons"; T1671): no heading moves, and a folder's ink, a document's and the heading's first letter start within 1.5 pt of each other. A name edited in its row that cannot be used (`edit.error`, T887) looks as every field whose value is refused (section 7, "A refused value"), its reason over the rows below; the reason goes out of view with the row.
- **List (ours; `list.tsx`):** a row's icon may be its filled twin (`isIconFilled`) and have a tone at rest (`iconTone`: primary by default, secondary, or the accent; T1141), said by each item, since a list has no columns. The rule is the table's: the title's ink on the accent selection and on the tint, its own tone on a gray fill (test/row-icon-ink.mjs). An item that asks for neither keeps its outline in its title's ink, and a disabled row's icon is dimmed with its title, whatever its tone.
- **Scroll edge treatments:** an edge fade (content masked to transparent at the edges, the fade growing as you scroll away from an edge) for translucent backgrounds, and a glaze (an overlay gradient to the surface colour, pinned to the scroll port, that leaves pinned controls unfaded) for opaque ones.
  - **Ours, a sidebar row at rest** is the primary ink, label and icon, the same as a selected row: the fill alone marks the selection (owner, 2026-12-21, T285: fewer shades of gray in the sidebar; it was the secondary ink). Counts and group labels are secondary; a disabled row fades whole (T862). In a window behind another every name and icon is secondary too, as the window's title is (owner, 2026-12-26, T862: "I think the sidebar text too should move to 2nd gray.").
  - **Ours, a sidebar row's tooltip** (T1974; the owner, 2026-12-31, of a kept folder that is away: "Changing the icon and adding the button should be enough, and a tooltip can explain."). A row may carry one (`SidebarItem.tooltip`): the library's tooltip, after the same rest, above the row, and the row's description to a screen reader. None over the row's buttons. Where the name is cut it says the name too. A count always stays whole and the name fades (same day: "I would keep the number always visible and fade the main text.").
  - **Ours, the edge fade on a window's sidebar** (T149; every Sidebar has it, with nothing to ask for, since T539: the owner, 2026-12-22, "we should scrollfade in all sidebars"; the sizes in packages/style/README.md, "Scroll fade"). In a window, the list meets the content panel's lines (T167, T176). The owner, 2026-12-18: "Two small changes to the sidebar with scrollfade: - Align the top with the black panel to the right. - Align the bottom with the black panel to the right. - That also means aligning the scrollbar start/end." And after trying it: "In the scrollfade page, the scrollbars are still not aligned with the top of the panel. When there are no rounded corners, the scrollbar insets should be 0. At the bottom, let's extend the list to the bottom, with the scrollfade touching the edge, and the bottom padding inside the list. But let's have a scrollbar inset so that the scrollbar aligns with the panel (which it also doesn't do today, a few px off)." So: the list's scroll area starts on the line of the content panel's top edge, where the top fade ends and the thumb starts (no inset: the list has no rounded corners, kit/docs/scrolling.md, "Insets"); in the unified layout it runs to the window's bottom edge, the bottom fade touching it, with the toolbar inset (8 pt, the panel's distance from that edge) inside it as a content inset, so the last row rests on the panel's bottom line at the end, and as the scroll bar's inset there, so the thumb ends on that line. The rows keep the place they had: the 4 pt a pane gave above its sidebar is the faded list's own content inset, so a pane holding a faded sidebar has no top padding of its own. Then, from pictures of the bar at both ends (T298), the owner, 2026-12-22: "On the panel lines for some reason doesn't actually look like \"on the panel's lines\". It looks like it goes beyond. Could we tweak it to be on the panel lines -2px or something?", then "Let's go for Lines -2 for now.", and of the space above the first section's title: "Let's do 0 for now. We'll need to tweak that further later anyway." So, in the unified layout, the thumb's ends stop 2 points inside the card's top and bottom lines (the card's rounded corner leaves its side short of the lines, so a thumb on them reads as running past it), and the list has no content inset above its first row (it was the pane's 4 points). A selected first row with no title above it so has the top 4 points of its highlight softened at rest; the owner was shown a room of 4 points beside it and kept the default (2026-12-23, T539: "Your defaults here look good. ship it."). The one exception is a sidebar whose first row is level with another list's (the Tasks app, T150: 7 points): that room is the Sidebar's `topInset`, inside the list, so the list and its fade still start on the panel's line. A List that is a window's sidebar (Messages' conversations: `isInSidebar`, T691) ends the same way, from the same numbers (packages/components/src/sidebar-ends.ts); its first row keeps the List's own 3 points above it, and its top is its own, under whatever stands over it. Not decided: outside a window, in a rounded card, the bar's top end meets the card's corner while scrolling. Held by the `fade.edges.*` checks (packages/components/test/fade.py), in light and dark.

## Proposed build order

Core primitives come first because every component after the first few needs one of them, and they are what gives both interfaces the same behaviour.

| Step | Build | Core primitives it needs |
| --- | --- | --- |
| 1 | Row, Column, Text, Icon | Icon element (vector paths with stroke and fill, size and stroke from the parent, one-layer opacity) |
| 2 | Button base, Button, Icon button, groups | Paint states (hover, pressed, focus-visible, disabled) able to change text colour; an open state; focus ring |
| 3 | Tooltip, Keyboard shortcut, command buttons, overflow label | Overlay layer; anchored positioning (side, align, offset, flip, shift, collision padding, anchor hidden); hover intent with a window-wide delay group; text measurement (truncation, balanced wrap); commands and shortcuts service |
| 4 | Text input, Text area | Text editing (single and multi-line, auto-grow by lines, caret colour, placeholder style, secret); key handling with stop |
| 5 | Switch | Checked state; the overshoot curve played exactly on position, a fade without overshoot on colour |
| 6 | Popup surface, Menu, Select | Dismissal (outside press, Escape, Tab); focus scope with roving highlight and typeahead; focus restoration; shared columns; scroll element with edge fade, no scroll bar, no chaining; popup material (backdrop blur) |
| 7 | Dialog | Modal focus trap; inert background; modal command scope; scrim; animation presence (enter and exit with retention) |
| 8 | Collapsible, Text link, Banner, Card, Empty state, loading indicators | Expanded state; underline; per-side hairlines; size-based variants (container queries); live regions; loops (spin, keyframed opacity, gradient sweep over text) |
| 9 | Image, image preview, File drop zone | Image element (cover, natural size, preview swap); drag and drop from other apps; window-relative sizes |

Steps 1 to 3 give the gallery something to show and exercise most of the styling vocabulary; steps 4 to 7 are where the core primitives are; 8 and 9 are mostly styling. The components of inventory.md marked "later" follow, starting with the ones a desktop needs most (checkbox, radio, menu separators and submenus, context menu, tabs, list and table, scroll area, toast, progress, segmented control, window frame, sidebar, toolbar).

## Open points

- **Loading buttons:** the reference has no busy state on buttons; dialogs disable their buttons instead. A library probably needs one.
- **Select placement:** answered (T125): over the trigger at the selected item, as macOS pop-up buttons.
- **Popup motion:** the reference's menus and tooltips appear with no animation; dialogs fade and scale. Answered for menus, selects and popovers (T291, T760): menus and selects open at once and fade as they leave, popovers fade both ways. Open for tooltips and dialogs.
- **Drop zone accessibility:** needs a non-drag alternative by design.
- **Banner tones:** only the amber notice exists.
