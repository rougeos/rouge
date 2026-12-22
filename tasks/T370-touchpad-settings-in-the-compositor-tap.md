---
id: T370
title: Touchpad settings in the compositor: tap to click and the like, changeable on a running session
status: queued
owner: trackpad agent
area: kit
created: 2026-12-22
updated: 2026-12-22T00:02Z
---

## Goal

Relayed by the Mac hardware's coordinator on 2026-12-22 as the owner's words while using our desktop on a laptop (a message between agents, not said to this coordinator directly):

"Also, we'll need an option to support tap-to-click."

The compositor configures each touchpad through the input library: tap to click, tap and drag, the scroll direction, the click method, disabling the pad while typing. Today it sets none of them, so each is at the library's default.

This task: the compositor applies a small set of touchpad settings to every touchpad, at start and to one plugged in later, and they can be changed on a running session with one command (as the display scale can). Where a person changes them (the Settings app) and where they are stored per user come later; until then they are the session's start values.

Part of T271 (D200: the compositor owns trackpad feel).

## Done when

- [ ] Tap to click, tap and drag, natural scrolling and disable-while-typing are applied to every touchpad at start and at hot-plug; the defaults are written down with their reasons and are the owner's to change
- [ ] Each can be changed on a running session by one command, and read back; a check with a virtual touchpad or, where the headless backend has no device, a unit check of the mapping from setting to the library's call
- [ ] Tried on the hardware through the Mac coordinator; landed on main
