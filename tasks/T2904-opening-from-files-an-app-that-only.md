---
id: T2904
title: Opening from Files: an app that only shows files gets them read-only
status: queued
owner: t2904-read-only-open
area: kit
created: 2026-12-31
updated: 2026-12-31T09:10Z
parent: T625
---

## Goal

An app that says it only shows files (X-Rouge-OpensReadOnly=true, D239) cannot change a file that is opened with it from Files.

Today only the Open dialog reads that line. The opener (openFile and openFiles) starts the entry as it stands, so Flatpak gives the app both reading and writing.

The design is settled in kit/docs/proposals/open-file.md: our code gives the document with the right to read alone, starts the entry with the path it got, and starts nothing if that cannot be done. It needs neither the chooser nor the dialogs.

To be there before Preview is in the image.

## Done when

- [ ] A sandboxed app with the line gets the file through the opener and can read it, not write, remove or replace it
- [ ] The same app without the line can save the file
- [ ] If the document cannot be given with reading alone, nothing starts and the caller is told

## Log

- 2026-12-31T09:10Z assigned: t2904-read-only-open
