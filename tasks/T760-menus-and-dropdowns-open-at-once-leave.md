---
id: T760
title: Menus and dropdowns: open at once, leave with the standard exit
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-23
updated: 2026-12-23T11:45Z
---

## Goal

The owner, 2026-12-23, in T291's thread: "For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit."

Menus, dropdowns and selects have no motion today, so the entrance is already instant. The exit has to be built: a closed menu stays on screen while it fades and takes no press meanwhile.

A menu whose place is taken by another one goes at once, as when moving along a menu bar.

Popovers appear and leave with the spring, as the preview the owner said yes to showed. Tooltips and dialogs stay as they are.

## Done when

- [ ] Menus, submenus, dropdowns and selects open at once and leave with the standard exit, drawn inside the window and as their own surface (T535)
- [ ] A press, a key or a second right-click during the exit acts as if the menu were gone; assistive tools no longer see it
- [ ] A menu replaced by another one (menu bar, submenu) goes at once
- [ ] Reduce Motion: no exit
- [ ] Checks that fail without it, a run read, changes.md, landed

## Log

- 2026-12-23T11:39Z started
- 2026-12-23T11:39Z Read and tried how a closed menu can stay on screen without taking a press. No code yet; three questions are with the coordinator.
  - Drawn in its window, it works with the renderer as it is: the closed menu fades on the standard exit, is out of the tree at once, and a button behind it takes a press while it fades. Tried off-screen, through the inspect interface; the real pointer and keyboard are still to be checked.
  - In a surface of its own (T535, off by default) it cannot work that way: the popup holds the keyboard and the next press until it is destroyed. The compositor would have to draw the fade.
  - Asked: whether that part becomes its own task, whether Reduce Motion means a short fade or none, and whether to start from the adoption's branch.
- 2026-12-23T11:45Z The coordinator answered yes to all three (#5349, 11:45Z).
  - This task covers menus drawn in the window. The fade of a menu in its own surface becomes a compositor task, which the coordinator files; until then such a menu closes at once.
  - Reduce Motion: the standard's short fade in place.
  - The branch starts from the adoption's once its hosted run is read. The check that counts uses the real pointer and keyboard: a press on what is behind at the first moment after the close, and typing at once after it.
- 2026-12-23T11:45Z The plan, from reading the menus, the layer and their checks. The branch waits for the adoption's run.
  - The menus' panel (one for menus, submenus, context menus, menu bars and selects) takes the standard exit; it has no entrance.
  - The popover's panel takes the standard entrance and exit.
  - One rule in the overlay layer: in a commit that opens an overlay, the ones it removes go at once. It also covers a submenu handed from the pointer to the keyboard, which is remounted today.
  - Checks, with the real pointer and keyboard: a press on what is behind at the first moment after the close; typing at once after it; a second right-click elsewhere during the fade; the menu bar and submenus replaced at once; Reduce Motion.
  - To look at: the menu's blurred material while it fades.
  - Pages: overlays.md (it says removal is immediate), overlay-surfaces.md section 9, motion.md, changes.md.
