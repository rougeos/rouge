---
id: T773
title: Apps: the list of installed apps, and starting one by its id
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T14:59Z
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
- 2026-12-23T12:41Z Two needs from Files' removal of an app (T771), told by the apps coordinator, for the interface when this step begins.
  - Whether an app is the system's own stays right when that changes: a copy in the image can take the place of the person's.
  - An id alone does not tell a removal, a reinstall under the same id, or that replacement apart. The apps coordinator has asked the base system whether a removal can name the installation it was confirmed for (T770, T807).
  - If the answer is a mark of the installation, the list carries it beside the id. Nothing designed yet.
- 2026-12-23T12:42Z The base system answered the question on removals: its apps service compares, so our list needs no mark of its own.
  - A removal names the id, the source and the place as that service's own List gave them. If the app is no longer from there, nothing is removed and the answer is Changed.
  - An update from the same source is not a change. An app in the image is never removed; the person's copy of one can be, and the system's comes back.
  - For this step: an app that is also in the image counts as part of the system. To settle in the design: whether installedApps() carries the source and the place, or Files reads them from that service.
- 2026-12-23T12:48Z The way a removal names an installation has moved on since the entry above: Files' trial (T818) now uses an opaque installation id given by the base system's apps service, which tells a reinstall apart too.
  - That id is the service's. Whether installedApps() passes it on or Files reads it from the service is settled in this step's design, from the service's interface as it then stands (T807).
- 2026-12-23T14:35Z The kit coordinator, 2026-12-23: the names of installed apps have one reader, T613 step 2's (source `apps.names`), and the icon is added there as a step of its own. No second reader is built, so this task's design starts from that one.
- 2026-12-23T14:59Z The list of apps is built on the one reader of T613 and T869 (names, then icons). Two more fields are asked of it: NoDisplay, and whether the entry is the system's own.
