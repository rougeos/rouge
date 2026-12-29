---
id: T2501
title: Dock: Quit in the menu of an app that is open
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T00:41Z
parent: T662
---

## Goal

The dock's menu of an open app has no Quit today. It offers Force Quit, and only for an app that does not answer. A person who comes from another computer looks for Quit there.

The compositor learns to ask the windows of one app to close with T111 (a disk that is in use offers "Quit and Eject"). The dock's Quit is the same word.

An app with unsaved work comes to the front with its own question, and nothing is ended by force.

## Done when

- [ ] An app's menu in the dock has Quit, which asks its windows to close as the app's own Quit does, unsaved work with its question; seen in a check, also for an app with a dialog open, a minimized window and no window
- [ ] The same for the Apps row of Task Manager is said to Apps (T1151)
