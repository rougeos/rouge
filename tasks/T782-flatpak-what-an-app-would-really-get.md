---
id: T782
title: Flatpak: what an app would really get here, before it is installed (for the App Store)
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:02Z
---

## Goal

The App Store (T508) shows what an app asks for before it is installed. On our image an app gets less than it asks for: the ceiling (D184, D190) narrows it.

Example, Text Editor from Flathub: it asks for the whole disk (`filesystems=host`); here it gets the person's folder.

Our Flatpak already says what an installed app really gets (`flatpak info --show-permissions`). For an app that is not installed there is no answer, and the store must not work it out by itself: a second copy of the rules would drift from the real one.

Wanted: one answer from the base for an app that is not installed, from the same code that applies the ceiling at a start.

## Done when

- [ ] One command prints what an app from a source would get on this machine, without installing it, in the form `flatpak info --show-permissions` has
- [ ] It gives the same lines as `flatpak info --show-permissions` once that app is installed: checked on a list of real apps in the VM tests
- [ ] What was asked for and is not given can be read from it, for the store's page
- [ ] The apps coordinator is told, with an example

## Log

- 2026-12-23T12:02Z Coordinator: placed after T756 in the plan, since both change our patch of Flatpak. The App Store has started and the owner's choice gives it priority
