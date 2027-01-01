---
id: T2969
title: Dev environments: after Start Again the linked app comes back behind another window
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T11:59Z
parent: T2357
---

## Goal

The dialog that links VS Code to an environment ends with Start Again. On the test PC (image 35) VS Code ended, Files behind it got the keyboard, and VS Code's new window opened behind Files. It looks as if the app was closed.

The person pressed Start Again, so its new window should come in front.

## Done when

- [x] After Start Again the app's window is in front and has the keyboard

## Log

- 2026-12-31T16:32Z started
- 2026-12-31T17:26Z Looking for where the press on Start Again is lost.
- 2026-12-31T17:28Z Found it: the order to quit uses up the press, so the start that follows has none. A fix in the compositor (only for the link's order) and a check are committed; hosted runs going.
- 2026-12-31T18:33Z Fixed on kit/t2968-own-dialog (1d1085a3fd): the link's order to quit leaves the press for the start. Hosted arm64 and x86_64 green, red without the fix; after a press elsewhere the app opens behind with the mark. Checked with a stand-in app only. A close that takes more than 10 s still opens behind.
- 2026-12-31T18:36Z Read whole by the coordinator, accepted and joined into build 87 (538424b461, pushed). Its last whole runs on both processors are going: kit 53018120466, desktop 53018124087.
  - Left: Start Again with the real linked app on an image. An app that takes more than ten seconds to close still comes back behind.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: a real app linked from the dialog, on image 38. An app that takes more than 10 s to close still comes back behind.
- 2027-01-01T11:57Z Tried on the test PC with image 39 and VS Code from Flathub, unlinked and then asked for a terminal inside it: Link took the first press, Start Again ended it and started it anew, and its new window was in front with the keyboard within two seconds, over Settings and Tasks.
- 2027-01-01T11:59Z checked: After Start Again the app's window is in front and has the keyboard
- 2027-01-01T11:59Z Closed by the coordinator: seen working on the test PC with image 39 by the base system's coordinator, with the real programs.
- 2027-01-01T11:59Z done
