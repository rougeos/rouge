---
id: T773
title: Apps: the list of installed apps, and starting one by its id
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T12:30Z
---

## Goal

An app can list the installed apps, with each one's name in the person's language and its icon, and start one by its id.

Two places need the same thing: the launcher, and the apps folder in Files (T771). Each reading desktop entries by itself would give two lists that differ.

T625's package (@rouge-kit/apps) already reads the entries to open a file, so the list belongs there.

## Done when

- [ ] installedApps(): id, name, icon, whether it is one of the system's own; it follows an install and a removal without being asked again
- [ ] startApp(id): the running app comes forward, another starts; the result says which, or why not, as openFile does
- [ ] Which apps may read the list is written down: the names of what a person has installed are private, so an app that is not ours gets it only by the owner's word
- [ ] The launcher's prototype and Files use it; the start is timed

## Log

- 2026-12-23T12:25Z Task Manager's agent asked for the list's interface. Told what is settled: the id is the entry's file name without .desktop, and an app runs under app-<id>.service or, opened from another app, app-<id>@<number>.service.
  - Still to be designed here: the icon's type, how the list is followed, and how 'not available' differs from an empty list.
- 2026-12-23T12:30Z A need from Task Manager's design (T506), for the interface when this step begins.
  - Its rows are Kit's Table, whose picture takes a DecodedImage: a path or bytes do not work there.
  - The icon must be one stable object per app while the rows' readings change, about 32 pixels for the 16 pt box.
  - So the list gives a decoded picture that stays the same object, or a shared lookup that does. Not designed yet: T625's entry point comes first.
