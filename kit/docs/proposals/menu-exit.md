# Menus that leave with the standard exit (T760)

**Status: a proposal, 2026-12-23; nothing of it is built.** What a closed menu does while it fades,
who hears the pointer and the keys meanwhile, and what is checked. Sources: **(R)** read in our
files, **(N)** read in the renderer at its pin, **(M)** measured off-screen on a Mac through the
inspect interface, on a small app with one modal overlay.

## Decided

- The owner, 2026-12-23 (T291): "For appearing and leaving, yes let's move to the spring. For
  dropdowns and menus: instant entrance, and standard exit."
- The standard exit is Appear's way out (D229): a spring of 0.2 s with no bounce, a fade that
  shrinks to 96%. An element with no spring of its own gets it by default (T291).
- Kit coordinator, 2026-12-23: this covers menus drawn in the window. A menu in a surface of its own
  (T535, off by default) closes at once until the compositor can draw its fade, a task of its own.
  With reduced motion a menu keeps the standard's short fade, in place.

## What changes

| Piece | Today | Then |
| --- | --- | --- |
| Menu, submenu, context menu, menu bar's menu, select's list (one panel, `menuList.tsx`) | opens and closes at once | opens at once; `exit-scale` |
| Popover (`popover.tsx`) | opens and closes at once | `enter-scale exit-scale` |
| The menu bar's live titles over an open menu (transparent) | gone at once | the same |
| Tooltip, dialog | at once | the same (not asked) |

No `motion-*` class on either panel: the defaults are the standard's. The interface of the
components does not change.

## A closed menu is gone, but for its picture

Nothing has to be added for this; it is what the renderer does with a leaving element.

- It is out of the tree in the commit that closes it, so assistive tools and `find` do not see it (M).
- It takes no press, hover or key, and a closing modal counts as gone: what is behind can be
  pressed and focused, and focus goes back to the trigger, in that same commit (N). A button behind,
  refused while the menu was open, took a press with the menu at 62% opacity (M).
- The press outside that closes a menu is still not passed on, as today (docs/overlays.md). The
  next one is.
- Opened again while it fades, it is whole at once (M).

## A menu that takes another's place

Along a menu bar, from one submenu to the next, or when a submenu goes from the pointer to the
keyboard (which makes a new list, R), a fade would show two menus at once. One rule, in the overlay
layer (`overlay.rs`), and nothing in the components:

> In a commit that opens a menu, the menus it closes go at once.

- How: in that commit the layer sets its children's exit to no time (`child_exit_motion`). It wins
  over the leaving element's own curve, and it does not touch one that is already leaving (N). The
  layer knows which overlays are new by comparing with those it drew last. Not tried yet: that a
  menu, which reaches the layer as a portal, counts as the layer's own child here. It is the first
  thing to try; if it does not, the leaving panel's own exit has to be set instead.
- "A menu" is an overlay whose role is a menu or a list box. A choice that opens a dialog, or a
  tooltip that comes up, therefore does not cut the fade.
- A second right-click elsewhere: the press outside closes the first menu in one commit, the
  second menu opens in a later one, so the first goes on fading where it was.

## To look at when it is built

Each could change what is proposed above; the first two are the owner's to see.

1. **The select.** Its list lies with the chosen row over the trigger. While it fades, the trigger's
   new label shows through the old list, and two different words can overlap for 0.2 s.
2. **A menu with a submenu open.** Both leave together, each shrinking about its own middle, so the
   4 points they share may open into a gap.
3. **The material.** The panel blurs what is behind it. Whether the blur fades with the panel, or
   stays and then drops, is not known.
4. **What it is placed against leaves with it.** A submenu is placed against a row of the closing
   menu, a context menu against a point that goes too. They must stay where they were drawn.
5. **A dialog opened by a choice.** The fading menu must not be drawn above the dialog's scrim.

## Checks

With the real pointer and keyboard in our compositor (as `focus_dismiss.py` does), each seen to fail
once without the change or with the fault put in:

- `menu-exit.fades`: closed by Escape, by a choice, by a press outside and by the window losing the
  focus, a menu opens whole in its first frame, then fades for 0.2 s. The same for a context menu, a
  submenu and a select.
- `menu-exit.press-behind`: a press on a button behind, in the first frame after the close, reaches it.
- `menu-exit.keys-at-once`: a letter typed at once after Escape goes to the field that had the focus.
- `menu-exit.second-right-click`: a second context menu opens during the fade of the first.
- `menu-exit.replaced`: along a menu bar and between submenus, no frame draws two menus.
- `menu-exit.popover`: a popover fades and grows in, and leaves with the standard exit.
- `menu-exit.reduced`: with reduced motion, a fade in place with no change of size.
- `menu-exit.settled`: 0.5 s after a close, the picture is the one from before the menu opened.

Existing checks that take a picture right after a close would see a menu that is fading: those wait
for the window to be idle first, and keep their bounds.

## Pages it changes

`docs/overlays.md` ("No motion", and the menus' and popover's lines), `docs/proposals/overlay-surfaces.md`
section 9 (keeping the surface to fade would swallow the next press: the popup holds the pointer and
the keyboard until it is destroyed), `docs/motion.md`'s table, `docs/changes.md`.

## Order

1. The panel's exit and the layer's rule, with the first five checks, on Linux.
2. The five things to look at, as pictures and in the canvas; the select and the submenu go to the owner.
3. The popover, reduced motion, the pages, and a full run.
