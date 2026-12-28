---
id: T2366
title: Full screen: our own apps' toolbar comes down with the menu bar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T11:03Z
parent: T1639
---

## Goal

When the menu bar comes down over a full screen window of one of our apps, it covers the app's toolbar. On a Mac the toolbar goes down with it and stays usable.

The owner, 2026-12-28, in the thread of T1639: "As a different task: make it so that the app toolbar of our own kit can also go down like on mac when the menu appears."

The bar itself crops the picture and does not move it (T1639). So the desktop has to tell a window of ours how far the bar is down, in step with its motion, and the library's window frame moves its toolbar by that much, over the content.

It begins once T1639's look is settled. It is first drawn in the same preview.

## Done when

- [ ] In full screen, a window of ours moves its toolbar down with the menu bar and back up with it; nothing else in the window moves
- [ ] The owner has seen it move and said that it is right
- [ ] Apps need nothing for it: WindowFrame does it
