---
id: T2904
title: Opening from Files: an app that only shows files gets them read-only
status: in-progress
owner: t2904-read-only-open
area: kit
created: 2026-12-31
updated: 2026-12-31T10:06Z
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
- 2026-12-31T09:18Z started
- 2026-12-31T09:18Z Built: the opener gives a Flatpak with the line each file by the document portal with read alone, and starts it with that path; the word's reading is now one function in kit-core that the portal backend uses too. Pushed on kit/t2904-read-only-open; hosted checks next.
- 2026-12-31T10:06Z Hosted checks on arm64 and x86_64 at 6b34df87 (jobs 52941627850, 52941609363): framework, Files and portal-backend tests and clippy pass; the new checks fail against the code before the change. Running now: the opener against the real document portal and a real small Flatpak.
