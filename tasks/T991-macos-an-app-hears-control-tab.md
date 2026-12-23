---
id: T991
title: macOS: an app hears Control-Tab
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T19:30Z
---

## Goal

On a Mac an app of ours never hears Control-Tab: the system keeps the key for moving among a window's own views, unless the view says that it wants it. So an app cannot use it to go to the next tab, and it cannot leave a document's text.

Read on 2026-12-23 in the renderer (T791): it says so only with a feature that also brings private interfaces of the system, which our build leaves off. The renderer already sees each event first in its window, and could hand this key on from there with public interfaces alone.

## Done when

- [ ] On the macOS job, an app hears Control-Tab and Shift-Control-Tab as shortcuts and in a focused text, with no private interface of the system
- [ ] The keys that move among windows and views elsewhere are as before; full keyboard access included
- [ ] The patch is in the fork's pin, and T791's text says the same way out on both systems

## Log

- 2026-12-23T19:24Z started: Reading the renderer's macOS key path at ebdc7cf0; public interfaces only.
- 2026-12-23T19:30Z The patch is written and type-checks for macOS: `control-tab-reaches-the-view-macos.patch`, on `kit/t991-control-tab`, against ebdc7cf0.
  - The renderer's window already sees each event in its own `sendEvent:`. There it now gives Control-Tab and Shift-Control-Tab to the content view while the view has the keyboard, by the way every other key goes.
  - Only public interfaces. By AppKit's documentation the menus are asked before the window gets the event, so a menu item on this key should still run; that is read, not tried.
  - Type check for the Mac on a hosted Linux job: gh-51418948975, with and without the private feature. Nothing has run on a Mac.
  - A new check, `os.mac.control-tab`: next and previous tab on these keys, from a field and with nothing focused, and Tab and Shift-Tab as before. T791's check asks again for Control-Tab in the text.
