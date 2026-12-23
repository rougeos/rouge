---
id: T947
title: Table — Navigate into a folder without choosing it for Open
status: queued
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T17:46Z
parent: T935
---

## Goal

A file chooser can enter a folder but can only give the caller a file. In particular, T943 can take the user to the destination of a folder link. The link itself cannot be chosen as a file or a folder.

A Table with report.txt, a folder link to Projects and an unavailable file link is enough to show this. A disabled row is skipped in selection. The public onOpen contract expects selected rows. Relying on the second mouse press leaves no obvious way to use the keyboard or assistive technology.

## Done when

- [ ] Agree a supported pattern with Apps. Explain how selection, focus, activation and Select All behave. Reuse existing Table behavior if it already covers this.
- [ ] Exercise mouse, keyboard and accessible activation. The user can enter Projects, but neither link is confirmed. A disabled file stays inert. Tell Apps T943 how to wire it.

## Log

- 2026-12-23T17:46Z assigned: t642-table-pictures
