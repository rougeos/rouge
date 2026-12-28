---
id: T2376
title: A Latin second layout in the keymap that apps get
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T12:13Z
parent: T1796
---

## Goal

With a non-Latin keyboard layout alone, shortcuts do not work in most apps of other makers.

The compositor gives apps a keymap with one layout. With a Russian one, Control-C has no Latin letter for an app to find.

## Done when

- [ ] With a non-Latin layout alone chosen, copy, paste and select all answer in a GTK field, a Qt field, Firefox and a terminal, with Control and with Command

## Log

- 2026-12-28T12:13Z Found by T1796's trial (hosted run gh-52289779213, our compositor with a Russian layout alone):
  - GTK 3, GTK 4, Qt 6 and Firefox text fields: Control-A does not select all and Control-C copies nothing. Command does the same, since it is told as Control.
  - Konsole: Control-C types the Cyrillic letter; no interrupt.
  - Chromium: copy, cut and paste work.
  - Kate: not judged.
  - Shift-Insert still pastes.
  - The compositor types with one layout (layout.rs); with a second, Latin group, toolkits have a letter to fall back to (not tried).
  - What others do, from public pages (search summaries, not confirmed by opening them):
  - macOS: non-Latin layouts generally type Latin while Command is held, as an Apple engineer says at developer.apple.com/forums/thread/810390.
  - Linux: the fault is reported against several toolkits where only the non-Latin layout is loaded; desktops commonly keep a US layout as a second group (from memory, not checked).
