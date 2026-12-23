# The system's own menus on macOS (a trial, T624)

Status: a trial behind a switch. The kit coordinator accepted its shape on 2026-12-23. Whether
macOS takes it by default is the owner's call, after the pictures.

The owner, 2026-12-22, on the faults of our own popup menus on macOS (T621):

> If macOS support is so annoying, could we use native menus on mac? They're close enough that
> they should be compatible no?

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
| `shortcut` | Shown beside the title, from the same `Mod+Shift+N` form. It registers nothing. |
| `submenu` | A native submenu, its title only. |
| `separator` | A native separator. |
| `icon` | None in the trial: dropped. |
| `group` | A disabled item with the group's label. |
| `isDestructive` | Drawn plain: AppKit's menus have no red item. |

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

What comes with it on macOS: the system's material, keyboard navigation, type-ahead, Escape and
VoiceOver. On this path, that answers the blur (T530) and the screen reader question (P2) for
menus.

## Where the switch is

Nothing of the renderer or of AppKit appears in what a developer writes.

- **Protocol.** `docs/protocol.md`, "A menu shown by the system": the entries as data (value,
  label, isDisabled, isChecked, shortcut, submenu, separator, group); where it opens (an
  element's key, or a point in window points); a select's chosen value; a minimum width.
- **Backend.** One file, `crates/backend-rune/src/system_menus.rs`, the only place that names
  the renderer's menu. It reads `KIT_SYSTEM_MENUS=1` once, on macOS only. Two request ops:
  `system-menus` (on or off) and `system-menu` (open one). One event, `system-menu-closed`
  (the picked value, or none).
- **Components.** Only `menuList.tsx`, which Menu, ContextMenu and Select share. It asks once;
  when on, it opens the system's menu instead of drawing its overlay, and its own `onPick` and
  `onClose` run from the event.

## While the system's menu is open

AppKit tracks a menu in a loop of its own on the main thread, until the menu closes.

- The JavaScript thread is not the main thread: timers, data and React go on.
- The renderer opens the menu from a run-loop block after its handler returns, so that its
  observers (in the common modes, which include the tracking mode) keep delivering redraws,
  display ticks and wakes. By its source, the window keeps drawing behind the menu: an animation,
  a live title, a counter.
- That is the renderer's claim, not yet a measurement. The check measures it: the window's frames
  and a counter that a timer moves, while the menu is open, against the same seconds with it
  closed.
- A hang in a pick handler shows the same way as today: the menu has already closed.

## The check

`packages/components/test/overlay_surfaces_mac.py` gets a third path, `system`, in the same
app with `KIT_SYSTEM_MENUS=1`:

- opens, chooses, a submenu, a select and a context menu;
- the press outside: consumed or not, said;
- a Command chord with the menu open;
- the window's frames while it is open.

The pictures for the owner come from the hosted macOS job: the helper captures the windows of
our own app's process only, the window and the menu's window, which AppKit creates in our
process. If the runner refuses the capture, the line says UNJUDGED with the reason, and the
fallback is the macOS test VM's screen, of our own app only.

## What a real version would want from the renderer

None of these is in the trial.

- An item's image from our icon, drawn as a template image: about 100 to 150 lines.
- Section headers for a group's label (macOS 14 and later; a disabled item before): about 40 to
  60 lines.
- Center and end alignment: the menu's size measured before it opens, as already done for right
  to left: about 30 to 50 lines.
- A destructive item drawn red, which AppKit's menus do not do on their own: about 20 lines, and
  the owner's call whether we want it.
