---
id: T613
title: Menu bar: an app's name from what it installed, not from a table (Files shows its id today)
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T04:09Z
---

## Goal

Seen by the OS coordinator on the lab PC, 2026-12-23: with the Files window in front, the menu bar's app name reads "com.rougeos.Files" (the id), where the demo's reads "Demo".

Cause: the bar keeps a small table of our apps' names by id for this early version (focusedAppName.tsx), and an app outside it is shown by its id. The real Files app is not in it.

Two steps:

- now: the apps the image ships are named in the table, Files first, so that no app of ours shows its id;
- then: the table goes. The bar takes an app's name from what the app installed (its declaration, or its desktop entry for an app that is not ours), read by the system helper, in the session's language. A design first: which file is read, who reads it and when, what is shown while it is not known, and what a client that lies about its app id can make the bar show (a name is shown, never trusted).

## Done when

- [ ] Every app in the image shows its name in the bar; a check holds it for Files
- [ ] A design for names from installed declarations and desktop entries, read by the coordinator
- [ ] Built: the table removed; an app that is not ours shows its desktop entry's name; checks; landed on main
