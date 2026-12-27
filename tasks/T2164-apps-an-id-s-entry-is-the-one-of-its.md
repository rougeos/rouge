---
id: T2164
title: Apps: an id's entry is the one of its installation, in the list, the name and the start
status: in-progress
owner: t1796-command-key
area: kit
created: 2026-12-27
updated: 2026-12-27T18:43Z
---

## Goal

An app's entry can stand in several folders: the image's, those of the installed apps, and the person's own.

The image's comes first already. Between the others the person's own folder comes first today, as on other desktops.

On this desktop apps come from Software, so the installed entry is the one a person means: image, then installed apps, then the person's own folder.

The rule is `app_folders`, which the framework's core and the desktop's helper both follow.

## Done when

- [ ] An id that is installed is named, drawn and started by its installed entry, whichever folders have one of the same id
- [ ] An entry whose id only the person's own folder has is listed and started as today
- [ ] The launcher's list, the names in the menu bar and the start agree: one rule, read in one place, each side with a test seen red

## Log

- 2026-12-27T18:43Z started
