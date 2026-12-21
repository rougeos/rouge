---
id: T083
title: A menu-bar fallback for apps without system-level menus: a declared menu that sends shortcuts (Q161)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T21:45Z
---

## Goal

For the future vision, not for now; a proposal of the owner's, not a decision.

The owner, 2026-12-17: "We might also want to create a fallback system for apps that don't support system level menus (like on macOS).

Maybe something declared in the flatpak that defines the menu and for each item maps it to a keyboard shortcut. On such apps, the OS would send the shortcut on click."

This is point (e) of Q149 (apps that export no menu), now with a proposed answer; its open points are Q161:
- where the declaration lives when the app's vendor will not write one (in the Flatpak, or in a file the project ships for that app),
- how the compositor delivers the shortcut to the app's window,
- what to do with items that have no shortcut, and with state the OS cannot know (ticked, greyed-out and changing items).

The ChatGPT and Claude apps (D164) are the first candidates.

Created by the OS coordinator from the owner's message; the kit coordinator owns it.

## Done when

- [ ] Checked: which common apps on Linux export their menus to a global menu bar, and which do not
- [ ] A design for the fallback, with its limits, put to the owner

## Log

- 2026-12-17T21:45Z assigned: kit coordinator
- 2026-12-17T21:45Z kit coordinator: taken. Kept queued and not started: for the future, by the owner's own words.
  - It belongs with the design of how apps publish their menus to the shell's global menu bar, which D80 (the desktop starts with a Mac layout) made necessary;
  - the fallback is the case of an app that publishes nothing. To be designed together with that interface, not before it.
