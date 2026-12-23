---
id: T662
title: Desktop: an app that is starting, or does not respond, shows in the dock and the menu bar
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T23:12Z
---

## Goal

The owner, 2026-12-23, answering T590 (nothing is shown until there is content): "You're right that we need a mechanism to show an app that hangs in the dock."

Since a window of ours opens only with its content, a start that hangs shows nothing at all. The dock and the menu bar must say that an app is starting, and then that it does not respond, with a way to end it (D63: as macOS does).

What exists: the launch knows when it was asked and when the first window came, and the app writes a line in the journal at 1 second. The compositor can ping a client.

## Done when

- [ ] A short design: the states (starting, not responding, ended by a fault), who tells them, and what the person can do; the dock's design round shows them; an app of ours that hangs before its first window is visible within a few seconds and can be ended

## Log

- 2026-12-23T07:39Z To take into account, found while designing the file dialogs (T625): the compositor's own test for a hung app misses the common case for our apps.
  - Their drawing runs beside the app's code, so it still answers the compositor while the code is stuck. The framework knows, since it sees that the app has not answered an input; that has to reach the dock.
- 2026-12-23T23:11Z assigned: t486-app-lifetime
- 2026-12-23T23:12Z started
