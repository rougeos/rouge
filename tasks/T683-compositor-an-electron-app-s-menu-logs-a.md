---
id: T683
title: Compositor: an Electron app's menu logs a popup the library does not know
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T09:03Z
---

## Goal

An app's own menu opens without an error in the compositor's log.

Read by the OS coordinator on the test machine on 2026-12-23, with a real Electron app (native Wayland): when its menu opened, the compositor logged once "surface missing from known popups", from the Wayland library it is built on.

The menu was drawn and closed correctly, so nothing is seen by a person today. It may hide a popup that is not tracked: not dismissed by a press outside, or left behind when its app ends.

## Done when

- [ ] The cause is known: the app, the library or our own popup code
- [ ] A popup in that state is dismissed by a press outside and goes with its app, with a check; or a reason why it cannot be left behind
- [ ] Fixed on our side, or a row in the desktop's upstream list

## Log

- 2026-12-23T09:03Z assigned: t451-window-align
- 2026-12-23T09:03Z started
