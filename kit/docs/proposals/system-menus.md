# The system's own menus on macOS (a trial, T624)

Status: a trial behind a switch. The kit coordinator accepted its shape on 2026-12-23. Whether
macOS takes it by default is the owner's call, after the pictures.

The owner, 2026-12-22, on the faults of our own popup menus on macOS (T621):

> If macOS support is so annoying, could we use native menus on mac? They're close enough that
> they should be compatible no?

## The verdict so far

Gains, the strongest first:

- **Of the two faults of our own popup menus on macOS (T621), one is gone and one improved.**
  - Gone: Command-W closes the window with a menu open. With a popup of ours open it does not
    reach the window.
  - Improved: a press on the desktop beside an open menu closes the menu and the windows stay,
    but Finder comes to the front. With a menu of ours the same press moves every window aside.
- The menu leaves the window at its edges, which is what the owner asked for, and has the
  system's material: nothing of ours blurs what is behind it.
- Keys, type-ahead, Escape, a press held and released on an item: the system's own.

Losses that small changes of ours fix. The width and the gap are in one patch of the renderer with
the icons and the red below (`patches/rune/proposed/popup-menu-items.patch`), and work in our app
on macOS 15 (hosted run 51327238859, 2026-12-23). The look is not written: it goes in only if macOS
takes the system's menus.

- **The look**, about 15 lines in our backend, none in the renderer: the whole application is
  given the look, not only its window (`NSApplication.appearance`, macOS 10.14). Today the menu
  follows the system's light or dark, not the app's. Nobody meets this: only our tests and the
  canvas can give an app a look of its own. Nothing should stay lost after it.
- **The width.** Without the patch a button's menu is as wide as its text or its button. With it, a
  menu and its submenus are 160 points or more, as ours are. A select's list is as wide as its
  button either way.
- **The gap.** Without the patch the menu covers about 5 points of its button's bottom edge, where
  ours leaves 2: AppKit puts the menu's content, not its edge, at the place it is given. The patch
  reads that space from AppKit: half the height of a menu with no items, 5 points on macOS 27.0.1.

Losses of the trial, not of macOS. The first version of this note, and the question put to the
owner, gave the first two as things a Mac menu cannot do. That was wrong: AppKit's public
interface has both. The same patch has them.

- **Icons.** A menu item takes an image (`NSMenuItem.image`). The renderer passes only one of the
  system's own symbols, by name, so ours were dropped. With the patch ours are template images,
  which the system colors as it does the title. From macOS 27 the system typically hides these
  images unless the app asks for them (`preferredImageVisibility`, in AppKit's header); it does.
- **Red for a destructive item.** AppKit has no "destructive" mark for a menu item, but an item's
  title can carry a color (`NSMenuItem.attributedTitle`). Looked at on macOS 27.0.1, light and dark,
  in a menu made by a script:
  - On the highlighted row the title keeps its red, hard to read on the blue. So the menu's delegate,
    told before a row is highlighted, makes the title and the icon white there, as the system's are.
  - On a disabled item the red turns pale, not gray. So a disabled one is left as the system draws it.
- **A group's label** as a section header (macOS 14), and **center and end alignment**: sizes at the
  end of this note.

Losses that stay after all of these: the system's own rows, text and spacing instead of our design,
and the first two limits below.

## What it is

On macOS, with `KIT_SYSTEM_MENUS=1`, a menu, a context menu and a select's list open as the
system's own menu instead of a menu we draw.

- Menu, ContextMenu and Select keep their props and their code. An app changes nothing.
- Linux keeps our drawn menus, which are the product's.
- The canvas on the Mac keeps them too, since that is where the owner judges their design. It
  never sets the switch.
- Popovers, tooltips and anything with custom content stay our own surfaces.

## A menu entry, natively

The renderer at our pin has a native pop-up menu on macOS: items, separators, submenus, a check,
a shortcut shown beside the title, placed at a point or over an item as a pop-up button does.

| Field | Natively |
| --- | --- |
| `value` | The item's id. On a pick the same value comes back: `onAction`, `onChange` unchanged. |
| `label` | The title, as the localized string when the menu opens. |
| `isDisabled` | A disabled item, drawn by the system. |
| `isChecked` | The system's check. |
| `shortcut` | Shown beside the title, from the same `Mod+Shift+N` form. It registers nothing. One of two strokes is not shown: the renderer cannot write it. |
| `submenu` | A native submenu, its title only. |
| `separator` | A native separator. |
| `icon` | The item's image, a template drawn from our glyph: the system colors it. Needs the proposed patch. |
| `group` | A disabled item with the group's label. |
| `isDestructive` | Red, its icon too; white while highlighted, and as any disabled item when disabled. Needs the proposed patch. |

## Each kind of menu

- **Menu.** Opens below its trigger, at its start: the trial has start alignment only. A press
  held on the trigger, dragged and released on an item, is the system's own tracking.
- **ContextMenu.** Opens at the press.
- **Select.** The chosen item is checked and placed over the trigger, as a pop-up button does;
  the list is at least as wide as the trigger. The select's `size` has no native form: the system
  uses its own rows.
- **Menu bar menus** (`menuBar.tsx`) are our desktop's bar and are not on this path. On macOS an
  app's menu bar is the system's main menu, another piece.
- **Previews** (`isInitiallyOpen`, `defaultSubmenu`, `defaultAt`) never open natively.
- **A text field's own menu** (right-click in a field) becomes the system's as well while the
  switch is on. Today it is dismissed, on every platform. The renderer has one setting for every
  menu of a window, so ours cannot be the system's while the field's is not.

Three limits come with the renderer's interface:

- The menu shows the entries as they were when it opened. Ours follows a change.
- An app cannot close it. If the app removes the menu's component meanwhile, the menu stays up
  until the person closes it, and what they choose then is dropped.
- The menu has the system's look, light or dark, not the app's. They differ only where an app has
  a look of its own, which only our tests and the canvas can ask for.

What comes with it on macOS: the system's material, keyboard navigation, type-ahead, Escape and
VoiceOver. On this path, that answers the blur (T530) and the screen reader question (P2) for
menus.

## Where the switch is

Nothing of the renderer or of AppKit appears in what a developer writes.

- **Protocol.** `docs/protocol.md`, "A menu shown by the system": the entries as data (value,
  label, isDisabled, isChecked, shortcut, submenu, separator, group); where it opens (an
  element's key, or a point in window points); a select's chosen value.
- **Backend.** One file, `crates/backend-rune/src/system_menus.rs`, the only place that names
  the renderer's menu. (`platform.rs` asks it whether to leave the renderer's menus on.) It reads `KIT_SYSTEM_MENUS=1` once, on macOS only. Two request ops:
  `system-menus` (on or off) and `system-menu` (open one). One event, `system-menu-closed`
  (the picked value, or none).
- **Components.** `menuList.tsx`, which Menu, ContextMenu and Select share. It asks once; when
  on, it opens the system's menu instead of drawing its overlay, and its own `onPick` and
  `onClose` run from the event. Two lines beside it, inside the library: a held press that the
  system's menu takes does not close the menu (`menu-hold.ts`), and Select names its trigger
  (`select.tsx`), over which the chosen item lies.

## While the system's menu is open

AppKit tracks a menu in a loop of its own on the main thread, until the menu closes.

- The JavaScript thread is not the main thread: timers, data and React go on.
- The renderer opens the menu from a run-loop block after its handler returns, so that its
  observers (in the common modes, which include the tracking mode) keep delivering redraws,
  display ticks and wakes. By its source, the window keeps drawing behind the menu: an animation,
  a live title, a counter.
- Measured with a counter that a timer moves every 50 ms: 19.1 counts and frames a second with
  the menu closed, 19.5 with it open. A fast animation was not measured.
- A hang in a pick handler shows the same way as today: the menu has already closed.

## The check

`packages/components/test/overlay_surfaces_mac.py` gets a third path, `system`, in the same
app with `KIT_SYSTEM_MENUS=1`:

- opens, leaves the window, chooses by the keys, by typing and by the pointer, a press held on the
  trigger and released on an item, a submenu, a select and a context menu;
- the press outside, on our window (consumed) and on the desktop (the menu closes, the windows
  stay where they are);
- Command-W with the menu open; and what a shortcut of an open menu's item does, told and not
  judged;
- the window's frames and a timer of the app's while it is open, against a second with it closed.

What Menu, ContextMenu and Select ask for, and what an answer does, is
`packages/components/test/systemMenu.test.mjs`, against a fake host, on any machine.

The pictures for the owner come from the hosted macOS job, light and dark, the three looks side by
side (drawn in the window, drawn in a surface of its own, the system's). They show the menus of
the runner's macOS, not of the owner's, where the system's menus may look different. The helper
(`packages/components/test/macpicture.swift`) captures the windows of
our own app's process only, the window and the menu's window, which AppKit creates in our
process. If the runner refuses the capture, the line says UNJUDGED with the reason, and the
fallback is the macOS test VM's screen, of our own app only.

## What was measured

Hosted runs 51289986829 and 51294537311, 2026-12-23, macOS 15.8.3 on the workflow's runner, input
posted through the system. The second judged everything: 37 PASS, 0 FAIL, 0 UNJUDGED.

- Work as asked: opening past the window's edge, Escape, the arrows and Enter, a typed letter, a
  press, a press held and released on an item, a pick from a submenu, and the select over its
  trigger with the chosen item checked.
- The press outside is consumed on our window. On the desktop it closes the menu and Finder comes
  to the front, but the windows stay where they are. In both of our own paths macOS moves them
  aside as well (T621).
- Command-W closes the window with the menu open. In a popup of our own it does not (T621).
- Command-C with Copy in the open menu chooses Copy and closes the menu.
- The menu is as wide as its text (71 points for five short items, ours 160), and covers about 5
  points of its trigger's bottom edge, where ours leaves 2. With the patch (run 51327238859): 160
  points wide, and 2 under its trigger.
- With the patch, in the same run's light pictures: our icons in the text's color, Delete red with
  its icon, white on the blue row, and a disabled Delete All gray as the system's own.
- Our app has not been run on macOS 27, whose menus look different and hide images by default; only
  the script's menu was seen there.
- The dark pictures show a light menu on our dark app: `-AppleInterfaceStyle Dark` given to the
  app's process does not change AppKit's menus.
- Not measured: dark menus on a dark system, VoiceOver, and a text field's own menu.

## What a real version would want from the renderer

None of these is in the trial. The icons, the red, the least width and the gap were on this list;
they are in `patches/rune/proposed/popup-menu-items.patch`.

- A call that closes an open menu, for an app that takes its menu away: not sized.
- Section headers for a group's label (macOS 14 and later; a disabled item before): about 40 to
  60 lines.
- Center and end alignment: the menu's size measured before it opens, as already done for right
  to left: about 30 to 50 lines.
