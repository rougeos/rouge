---
id: T340
title: Session: our own portal backend, the system appearance (Settings) first
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-22T04:58Z
---

## Goal

The image has no system appearance: its desktop portal has no backend, so nothing answers 'light or dark', an accent or reduced motion (found on the play image, T330).

Agreed with the OS coordinator, 2026-12-21: one backend of ours for every portal that shows or holds something of the desktop's, as interfaces of one session service (org.freedesktop.impl.portal.*), in desktop/ beside the compositor, in its own Cargo workspace. No GNOME, KDE or GTK backend in the image. Settings is the first interface: read-only and small. The file chooser, notifications, screenshots and the rest follow as the desktop reaches them.

The element, the portals.conf that names it for each interface it implements (and nothing for the others, so an app gets a clean 'not available'), and the unit in the session's slice are the OS side's, in a task of its own against this one.

Every sandboxed app reaches it through the portal: the rules for session services apply (os/docs/service.md), and it gets both outside readings before it merges.

Placed behind the session's bar, dock and Settings app.

## Done when

- [ ] A session service of ours implements org.freedesktop.impl.portal.Settings: color-scheme, accent-color, contrast, and reduced motion where toolkits read it, with change signals
- [ ] Our apps and shell surfaces, a GTK app and a Qt app on the image all follow one setting, changed while they run; checked in the headless session and on the image
- [ ] Both outside readings done and their findings fixed test-first, before it merges
- [ ] Where the setting is stored and who may change it is decided with the Settings app's design

## Log

- 2026-12-22T04:58Z assigned: unassigned
