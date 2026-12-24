---
id: D231
title: On a Mac, our apps use the Mac's own menus
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/13-app-framework.md
---

# D231: On a Mac, our apps use the Mac's own menus

When an app built with our framework runs on macOS, its menus, context menus and select lists open as the system's own menus. On Rouge, and on other Linux systems, they stay the ones we draw.

**Status:** decided on 2026-12-23 by the owner, on task T624. Being built.

## Context

Our apps can run on macOS too, and some will be released there. We draw our own menus, and until now they stayed inside the window. The owner ruled that out: "I don't think it should be a requirement that menus are drawn within window's edge. That's not how macOS works."

A menu that leaves the window has to be a small window of its own. On macOS our first version of that had two faults that come from how the system treats such a window:

- Command-W did not reach the app while a menu was open.
- A press on the desktop beside an open menu moved every window aside, as macOS does when the desktop itself is clicked.

The owner then asked: "If macOS support is so annoying, could we use native menus on mac? They're close enough that they should be compatible no?"

## What was considered

1. **The Mac's own menus, on a Mac.** Chosen.
2. Our menus, able to leave the window, with the two faults above.
3. Our menus inside the window, as before.

The question was first put to the owner with a mistake of ours in it: that a Mac's menus have no icons and no red items. The owner answered: "Are you SURE that mac menus don't support icons and red? Because I definitely see that in mac apps." They were right; it was only our first trial that had left them out. The question was asked again, with pictures of menus that have both.

## Why

This part is the reasoning the coordinator put to the owner, who chose that option.

- Command-W works while a menu is open.
- A press on the desktop no longer moves the windows aside.
- The keys and the typing to find an item are exactly the Mac's.
- Someone on a Mac gets the menus of every other app there.

## What it means

- **An app changes nothing.** `Menu`, `ContextMenu` and `Select` keep their props and their code; the framework decides how they are shown.
- Our icons, the red of a destructive item, and the width and gap of our menus are kept.
- Popovers, tooltips and anything with content of its own stay ours, on a Mac too.
- A right-click in a text field opens the system's menu too.
- The canvas, where the design of our own desktop is judged, keeps our drawn menus on every system.

## What it costs

- On a Mac our menus do not have our look: the rows, the text and the highlight are the system's.
- A menu that is open does not follow a change made meanwhile, and an app cannot close it.
- A press on the desktop beside an open menu closes it, but the Finder comes to the front.
- Two ways of showing a menu have to be kept working, and each is checked on its own system.
- The renderer carries a small patch of ours for the icons, the color, the width and the gap.
