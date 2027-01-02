---
id: T3125
title: Canvas: add a quick live 'Current desktop' showcase entry running real apps
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:45Z
preview: canvas kit/t3125-current-desktop: Current desktop
---

## Goal

Add a quick 'Current desktop' live showcase entry in the Canvas app so the owner can quickly show someone the current state of Rouge's desktop and run real first-party apps on macOS without booting a VM or Linux machine.

The owner, 2027-01-01: "Is there a place in the full canvas app where I can see the current state of the desktop? (And run apps)" -> "Sure. I just need something quick to show someone."

Keep it pragmatic and fast: compose our real current shell components (wallpaper, Top Bar / Menu Bar, Dock, Control Center, Launcher) in a full 1440x900 desktop frame inside Canvas, and let clicking Dock icons or Launcher open/focus/move/close our real first-party app components (Files, Notes, Software, Terminal, Preview, Task Manager — reusing their existing canvas fixtures/Fakes) in window frames. No need to simulate full compositor/Wayland semantics — just a clean, impressive interactive showcase.

## Done when

- [x] Canvas has a 'Current desktop' entry showing our real current Menu Bar, Dock, Control Center, Launcher, and wallpaper in a 1440x900 frame
- [x] Clicking Dock icons or Launcher opens, focuses, moves, and closes real first-party apps (Files, Notes, Software, Terminal, Preview, Task Manager) over their existing fake data fixtures
- [x] Verified cleanly in headless Canvas snapshot/checks and landed on main so the owner can open it immediately in the Canvas app

## Log

- 2027-01-01T21:58Z started
- 2027-01-01T21:58Z The desktop's parts and the six apps all have entries of their own on main; one agent puts them together in one entry, branch kit/t3125-current-desktop. It goes onto main by itself, without waiting for desktop 95
- 2027-01-01T22:04Z First version runs and is pushed on kit/t3125-current-desktop (541b297): canvas entry Desktop / Current desktop, stills at rest in dark and light looked at. Next: the presses, on a hosted runner.
- 2027-01-01T22:23Z Pushed f361fe9bb8. Hosted Linux run gh-53208285474: apps open and close, focus, minimize, drag, typing, launcher, Control Center, menus and status menus pass; one failure was the check's own order. Drag timing on a macOS runner is running.
- 2027-01-01T22:23Z checked: Clicking Dock icons or Launcher opens, focuses, moves, and closes real first-party apps (Files, Notes, Software, Terminal, Preview, Task Manager) over their existing fake data fixtures
- 2027-01-01T22:28Z preview: canvas kit/t3125-current-desktop: Current desktop
- 2027-01-01T22:37Z Terminal is in the desktop only where the module has the terminal's engine (Open Preview builds it); the whole canvas leaves it out. Hosted run gh-53209426708: ALL PASS. Open Preview is set to the entry on kit/t3125-current-desktop.
- 2027-01-01T22:50Z Looked at by the coordinator: each app, the launcher, Control Center and Terminal. Desktop 95 and the two small pieces after it are merged in (b2dcbbbed9), as the entry touches the library's window; its whole run is 53211112867. It can be opened from this task with Open Preview before it is on main; its Mac module is being built on GitHub, until then the first opening compiles for some minutes
- 2027-01-01T23:45Z checked: Canvas has a 'Current desktop' entry showing our real current Menu Bar, Dock, Control Center, Launcher, and wallpaper in a 1440x900 frame
- 2027-01-01T23:45Z checked: Verified cleanly in headless Canvas snapshot/checks and landed on main so the owner can open it immediately in the Canvas app
- 2027-01-01T23:45Z On main (cb4a7b4a8a); its whole run was green on both processors (53213344986). Open Preview on this task shows it with Terminal; the whole canvas shows it without, as it has no terminal engine. Left open until the owner has looked at it
