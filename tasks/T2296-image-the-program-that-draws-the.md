---
id: T2296
title: Image: the program that draws the approved locked screen gets its element
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T06:57Z
parent: T2218
---

## Goal

The compositor's side is on `main` since the fiftieth: a line to a program that draws the locked screen (T2218). The program itself, `kit/apps/lock`, comes with the next build of the desktop. An image needs an element for it. Until then the plain cover is seen, as today, and the password opens it.

**The model** is `kit/painter.bst`: the same six build tools, and `kit/launcher.bst` to run. No new package, no helper, no unit, no `.desktop` file, no bus name.

**The build**, in `kit/apps/lock`:

- `cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css`
- `cli.mjs shell-piece --name lock --installed "%{appsdir}/lock" --order 30 --out ../../../lock.shell`
- The element looks for `lock = yes` in the file it wrote. Without that line the program is a piece like any other and never seen on a locked screen.
- Order 30 is a proposal: after the desktop's own program, before the strip.

**What it installs:** the app under `/usr/lib/rouge/apps/lock` (its declaration, `dist/app.mjs`, seven language files) and `/usr/share/rouge/shell.d/lock.shell`.

**What the session offers it:**

- its display connection and its line, both from the compositor;
- the session bus, for the accessibility bus and for light or dark and reduced motion;
- three files it only reads: the person's name, whether there is a network, the battery. Where one is missing, that sign is left out;
- a Vulkan device, as for the painter.

The sign-in screen is not touched: its compositor starts without the shell's folders and keeps the cover.

**The lists that name it:** `oci/test/stack.bst`, `files/product-absent`, `tools/own-elements`, `docs/apps.md`, and in `base.yml` what no product image may carry.

**In the image's tests,** beside the painter: the piece `lock` runs and is the compositor's child; `lock_state` says its program runs and has drawn; after `lock` it is shown; ended, the screen stays locked and the cover is seen, then the program again. Its first answer came between half a second and 3.3 s after the compositor's start on machines without a graphics card.

**What to look at:** the session has one Node program more, about 170 MB without a graphics card. Tests with a limit on memory want a look for that.

The element has not been built yet.

## Done when

- [ ] `os/elements/kit/lock.bst` builds at a pin that has `kit/apps/lock`, and is in the test image's stack and in the lists that name the painter
- [ ] On the test image the locked screen is drawn by the program; with the program ended the cover is seen, and the program again once it is back
- [ ] Seen red once with `lock.shell` taken away

## Log

- 2026-12-28T06:57Z Kit's fifty-second is on its way with the program that draws the locked screen, switched off until this element is there. It is meant for the eighteenth joint branch. Kit sends the commit when it lands, and what the element needs beyond the text we have.
