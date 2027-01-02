---
id: T3143
title: Files: drag files and folders out of the window into another app
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T23:38Z
parent: T3142
---

## Goal

Nothing can be dragged out of Files yet. Kit has what it takes: rows of a table and of an icon grid can offer their files, with the whole selection (T1627, T2888), and the renderer offers them in the two forms that apps read. Files does not use it.

This is the part of T3142 that belongs to Files. The owner, 2027-01-01, on dragging files into any app: "Yeah that could work. Go."

It is a copy in every case: what is dragged stays where it is. Apps in a sandbox that only read plain file addresses get them through the compositor, which is the other part of T3142.

It comes after the Trash view (T2885), as both change the same rows.

## Done when

- [ ] A file, a folder and a selection of several are dragged out of Files into another app of ours and a GTK app, in the list and in the icon view, and the original stays
- [ ] Nothing in Trash can be dragged out, and a row whose name is not valid text offers nothing
- [ ] A large folder stays as fast as before, measured
- [ ] Seen on an installed image, also with a drop into an app in a sandbox
