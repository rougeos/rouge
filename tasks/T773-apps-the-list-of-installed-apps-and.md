---
id: T773
title: Apps: the list of installed apps, and starting one by its id
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T11:51Z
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
