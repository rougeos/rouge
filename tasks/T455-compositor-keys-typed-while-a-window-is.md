---
id: T455
title: Compositor: keys typed while a window is opening go to that window (type-ahead across a launch)
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T08:26Z
---

## Goal

Found while designing T444 (input held behind an app's outstanding answer): typing ahead across a window that is opening.

An app has one window per process today. A key that opens a window (a launcher's Return, a shortcut that starts an app) opens another process's window, and the compositor gives it the keyboard only when it maps. Keys typed in between go to the old window, so a person who types ahead loses the first letters or sends them to the wrong place.

The idea to weigh, not yet a design: the compositor holds keyboard input typed after the key that asked for the activation (an activation token made from that key) until the new window maps or a short bound passes (500 ms was proposed), then sends that input to the new window.

Design first. It touches who gets keystrokes, so it is read by both outside readers before it merges, and a held key must never be sent to a window the person did not expect.

## Done when

- [ ] A proposal: what starts the hold (which token, from which key), its bound, what happens to held keys when no window comes, when another window takes the focus first, and for the compositor's own shortcuts; how macOS and other desktops behave, from public documentation and from outside.
- [ ] The coordinator's choice, or the owner's where it is theirs (the bound, and whether it is on by default).
- [ ] Built with headless checks, read by both outside readers, checked by the coordinator and on main.
