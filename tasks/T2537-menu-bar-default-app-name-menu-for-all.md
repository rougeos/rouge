---
id: T2537
title: Menu bar: default app-name menu for all apps and Flatpak menu spec for incompatible apps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T04:42Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'There should be menu items when clicking the app name in the menu bar, even for apps that don't expose menu items. Also, once the format built, we'll need to let the flatpak coordinator know about how to expose menu items for incompatible apps directly in the flatpak def.'

Two deliverables:
- Clicking the focused app's name in the menu bar always opens a baseline OS-provided app menu (e.g. Hide, Hide Others, Quit) even when the app exports no DBusMenu/app menus of its own.
- Once the menu format/spec (T741) is settled, document and hand off to flatpak-coordinator how a Flatpak package definition can declare/expose menu items for incompatible third-party apps directly.

## Done when

- [ ] Clicking the app name in the menu bar opens a working default app menu (Hide / Hide Others / Quit, etc.) even for apps exposing zero menus
- [ ] Flatpak-level menu declaration format for incompatible apps is documented and handed off to flatpak-coordinator
- [ ] Verified on third-party apps without DBusMenu support
