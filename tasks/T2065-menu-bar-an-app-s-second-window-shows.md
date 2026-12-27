---
id: T2065
title: Menu bar: an app's second window shows the app's name, not its program's
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T13:10Z
---

## Goal

Two of LibreOffice's windows, its welcome and its question at saving, say "soffice" as their app. The menu bar then shows "soffice" as the app's name, and so does the line "Asking for attention: … soffice".

Seen on the test PC with the published image on 2026-12-27.

The desktop knows from the sandbox whose window it is. So the name can come from there whenever a window belongs to a sandboxed app, whatever the window says of itself.

## Done when

- [ ] LibreOffice's welcome window and its question at saving show "LibreOffice" in the menu bar and in the notice that an app asks for attention
- [ ] An app that is not in a sandbox shows the name it shows today
- [ ] A program in one sandbox cannot show the name of another app
