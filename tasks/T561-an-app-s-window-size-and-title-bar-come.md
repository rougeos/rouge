---
id: T561
title: An app's window size and title bar come from its package file, however it is started
status: in-progress
owner: app lifetime agent
area: kit
created: 2026-12-22
updated: 2026-12-22T18:22Z
---

## Goal

An app's first window takes its size and its title bar from flags on the command that starts it (`kit-react start --size 980x600 --title-bar hidden`), written in the app's package scripts. The files generated for the image (the desktop entry and the unit) start the app without them, so the Files app would open at the framework's default size with a title bar it does not want. Found on 2026-12-22 by the Files agent, from the generated service files.

What blocks: packaging Files in the image (the apps side's T519).

The smallest example: apps/files/package.json has `kit.minSize` in its `kit` field but the size and the hidden title bar only as flags in its scripts.

The fix is in the framework, not in the generated files: an app says its window's first size and its title bar in its package file's `kit` field, beside the minimum size, and every way of starting it reads them: the launcher, the desktop entry, the unit, a start by the bus, a second launch that opens a window in a kept app. A flag still overrides, for development.

## Done when

- [ ] The kit field holds the first size and the title bar; the launcher reads them, and a flag overrides; an unknown or malformed value is refused with a message naming the field
- [ ] A window opened by a second launch in a kept app, and one opened after a start with no window, has them too, with a check for each way of starting
- [ ] The generated service files need no window flag; the Files package file and the menu bar's move to the field (told to the apps coordinator, who changes Files); kit/docs/changes.md and app-structure.md say it; landed on a run the coordinator read
