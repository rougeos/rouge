---
id: T2969
title: Dev environments: after Start Again the linked app comes back behind another window
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T17:28Z
parent: T2357
---

## Goal

The dialog that links VS Code to an environment ends with Start Again. On the test PC (image 35) VS Code ended, Files behind it got the keyboard, and VS Code's new window opened behind Files. It looks as if the app was closed.

The person pressed Start Again, so its new window should come in front.

## Done when

- [ ] After Start Again the app's window is in front and has the keyboard

## Log

- 2026-12-31T16:32Z started
- 2026-12-31T17:26Z Looking for where the press on Start Again is lost.
- 2026-12-31T17:28Z Found it: the order to quit uses up the press, so the start that follows has none. A fix in the compositor (only for the link's order) and a check are committed; hosted runs going.
