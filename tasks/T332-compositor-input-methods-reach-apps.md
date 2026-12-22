---
id: T332
title: Compositor: input methods reach apps through the text-input protocol (no IBus portal)
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-22T04:58Z
---

## Goal

Input methods (for Chinese, Japanese, Korean and other languages typed through a composing step) reach apps through our compositor, not through a portal.

The OS coordinator's ruling on the Flatpak permission ceiling (2026-12-21): the IBus portal stays off the list, because the image has no IBus and input methods should reach apps through the compositor's text-input protocol. Seen in its audit: GTK 4, Qt and Electron apps start fine without that portal.

So the compositor carries the text-input protocol toward apps and an input-method side toward the engine, and the framework's own text fields speak it too. Which engine ships, and how a layout or method is chosen, is a later question for the owner.

Not a first brick: nothing is blocked on it until a language that needs it is supported. It waits behind the session's bar, dock and settings.

## Done when

- [ ] A proposal: the protocols carried (text-input-v3 toward apps, an input-method protocol toward the engine), where the candidate window is drawn (ours, as a shell surface), what the framework's text fields need, the engines that exist with their licences, and what the image must carry; the choices for the owner listed
- [ ] The owner's choices recorded
- [ ] Built in stages, each with checks: a GTK app and one of ours composing text through a test engine

## Log

- 2026-12-22T04:58Z assigned: unassigned
