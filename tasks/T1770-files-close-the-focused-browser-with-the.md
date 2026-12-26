---
id: T1770
title: Files — Close the focused browser with the standard keyboard shortcut
status: queued
owner: Files commands agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:05Z
parent: T1490
---

## Goal

On the installed desktop, Control-W did nothing while the close button worked. Files currently registers Back and Forward but omits Kit’s Close Window command.

Let the focused browser take the same close path from the standard shortcut as from its button. Keep Files running after the last window closes (D225). Leave transfer handling, the separate Quit choice and the New Window design unchanged.

## Done when

- [ ] Reproduce the missing shortcut, verify the standard command on the real Files keymap and check the focused window’s close path. Preserve history and selection shortcuts, and keep a preview from closing its host.
- [ ] Review the change and check Files on both Linux architectures with Kit. Verify the shortcut in the installed browser when that image is available.
