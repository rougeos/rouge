---
id: T383
title: Session: a settings portal backend of ours, so other toolkits' apps get our settings and start without a wait
status: queued
owner: kit coordinator (queued, not started)
area: kit
created: 2026-12-22
updated: 2026-12-22T01:45Z
---

## Goal

Our image has the portal's front half (xdg-desktop-portal) and no backend behind it. Nothing answers the settings portal.

So every app of another toolkit gets toolkit defaults for everything, and spec 02 (section 10.16) records GTK apps waiting up to 50 seconds at start in that state.

The study of T378 found that one backend of ours, answering the settings portal, is what carries our font, light or dark, button order, accent, reduced motion, cursor and icon themes to GTK 4, libadwaita, GTK 3, Qt 6 and Flatpak apps.

It is needed whatever the owner answers on T378; the answer sets what it serves beyond the standard keys.

Scope to settle before it starts, with the base system's coordinator: which other portal interfaces our session must answer first (file chooser, notifications, screenshots are separate work), where the backend lives (the session of spec 34), and what the image adds.

## Done when

- [ ] A settings backend of ours answers the portal in our session; a GTK 4 app and a Flatpak app start without the wait and show our font and button order
- [ ] Its values come from the same place as our own apps' settings
- [ ] The base system's coordinator has what the image needs
