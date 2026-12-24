---
id: T1315
title: Launches: an app opens when the program that asked has already ended (gio launch)
status: in-progress
owner: t1315-gone-caller
area: kit
created: 2026-12-24
updated: 2026-12-24T07:43Z
---

## Goal

Seen on the test PC on 2026-12-24 by the OS coordinator: `gio launch` on the entry of Files does nothing, twice of two. The app writes: "a launch (Activate) was refused: the caller's process could not be read".

gio sends its call on the session bus and ends at once. When Files asks the bus who called, nobody is there any more. The same call from a program that waits for its answer opens the window. A script's open and xdg-open are often in the first case.

The owner counts a start from a terminal or from another app as a real one (T511), so this has to work.

The coordinator's leaning: leave the rule about unknown callers as it is, and stop inviting such calls. The entry on the image says `DBusActivatable=true`, which tells every standard launcher to call the bus itself. Without that line they run the entry's `Exec`, our own start, which stays until it has its answer. Our own launcher goes on calling the bus, by a sign of our own or by the service file that is there already.

The other way is to take a call to show a window or to open a file from a caller that has gone. It lets a sandboxed app past a rule by ending quickly, so it is the second choice, and it needs outside readers.

## Done when

- [ ] gio launch and xdg-open, run from a script that ends at once, open the app's window: with the app running, and with it not running. Each ten times, on arm64 and x86_64.
- [ ] A file, a folder and one of our links reach the app the same way, whole, with odd characters in the name.
- [ ] The window comes forward when the press that led to it allows it, by the rules of T511.
- [ ] A sandboxed app, and a caller nobody can identify, are refused as today. No rule about callers is looser than before, or the change was read by both outside readers.
- [ ] Our own launcher and dock still call the app directly; their time from press to window is the same as before.

## Log

- 2026-12-24T07:33Z assigned: t1315-gone-caller
- 2026-12-24T07:34Z started
- 2026-12-24T07:34Z Branch kit/t1315-gone-caller made from 39eec92f5. Reading the launch rules and every reader of DBusActivatable before building.
- 2026-12-24T07:43Z Step 1 done (runs 51537439285, 51537875383): fault reproduced, gio launch 0/10 running and not running.
  - Exec path: 36 ms running / 117 ms not running to first frame, against 9 / 77 ms by the bus.
  - xdg-open on Rouge never uses the bus; links need %U.
  - Facts sent to kit-coordinator; going on to build: drop DBusActivatable, --uris %U for apps with links, a sign of our own for our launcher.
