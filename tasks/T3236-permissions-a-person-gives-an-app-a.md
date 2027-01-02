---
id: T3236
title: Permissions: a person gives an app a folder that it never asked for, and takes it back
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:34Z
parent: T2891
---

## Goal

In Settings, a person chooses any of their folders for an app, to read or to read and write, and can take it back.

Today an app can be given only what its package names.

The owner approved it on 2027-01-02 (T2891): "Yes. And design is good. Ship it!"

What stays closed: the folders that no app is given today (settings of the system, other apps' data, keys).

## Done when

- [ ] The form of the calls is agreed with Apps
- [ ] A folder given in Settings is in the app at its next start, with the right that was chosen; taken back, it is gone
- [ ] An app, or a program of the person's in a sandbox, cannot give a folder
- [ ] Folders that are closed to every app cannot be given, by any name or link
- [ ] Both outside readings are done

## Log

- 2027-01-02T10:33Z A design is written: new words in the answers service for a folder the person gives, and one Flatpak patch. With the coordinator for reading; nothing is built.
- 2027-01-02T10:33Z Form agreed with Apps put into the design: Settings is told whether a folder never asked for can be given, without trying.
- 2027-01-02T10:34Z The form of the calls is written and read; Apps and Kit have it. A given folder is one inside the person's own files, to read or to read and write, at most eight for an app. It is never made by the system, and it can be given once the app was opened a first time. Comes after T3235.
