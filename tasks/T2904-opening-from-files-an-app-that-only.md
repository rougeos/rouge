---
id: T2904
title: Opening from Files: an app that only shows files gets them read-only
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T625
---

## Goal

An app that says it only shows files (X-Rouge-OpensReadOnly=true, D239) cannot change a file that is opened with it from Files.

Today only the Open dialog reads that line. The opener (openFile and openFiles) starts the entry as it stands, so Flatpak gives the app both reading and writing.

The design is settled in kit/docs/proposals/open-file.md: our code gives the document with the right to read alone, starts the entry with the path it got, and starts nothing if that cannot be done. It needs neither the chooser nor the dialogs.

To be there before Preview is in the image.

## Done when

- [x] A sandboxed app with the line gets the file through the opener and can read it, not write, remove or replace it
- [x] The same app without the line can save the file
- [x] If the document cannot be given with reading alone, nothing starts and the caller is told

## Log

- 2026-12-31T09:10Z assigned: t2904-read-only-open
- 2026-12-31T09:18Z started
- 2026-12-31T09:18Z Built: the opener gives a Flatpak with the line each file by the document portal with read alone, and starts it with that path; the word's reading is now one function in kit-core that the portal backend uses too. Pushed on kit/t2904-read-only-open; hosted checks next.
- 2026-12-31T10:06Z Hosted checks on arm64 and x86_64 at 6b34df87 (jobs 52941627850, 52941609363): framework, Files and portal-backend tests and clippy pass; the new checks fail against the code before the change. Running now: the opener against the real document portal and a real small Flatpak.
- 2026-12-31T10:16Z The opener against the real document portal (xdg-desktop-portal 1.22.2) and a small Flatpak (flatpak 1.18.6), arm64 and x86_64, jobs 52945026050 and 52945012449 at 89b40948ac: passed, with the entry written by the check.
  - The app reads each file and folder and cannot write, shorten, replace or remove it; without the line it saves. A red run against the old framework is under way.
- 2026-12-31T10:25Z Red run against the framework before the change, x86_64 job 52946466387: with the line, the app writes and removes what it was given. Head 89b40948ac on kit/t2904-read-only-open.
- 2026-12-31T10:25Z checked: The same app without the line can save the file
- 2026-12-31T10:25Z checked: If the document cannot be given with reading alone, nothing starts and the caller is told
- 2026-12-31T10:25Z blocked: The first Done-when item waits for the coordinator: a question about where the design reads the line is in the agent's report.
- 2026-12-31T10:27Z unblocked
- 2026-12-31T10:30Z Built the tag that the coordinator decided: kit-react package names opens-read-only in the package's metadata, and the opener and the file dialogs' backend read it from the installed entry (kit/t2904-read-only-open, ad12fcd854 and the docs after it). The real-portal check now packages its viewer with kit-react and changes nothing in the installed entry. Running on both processors, with the package and core checks.
- 2026-12-31T10:49Z Real document portal and Flatpak, viewer packaged by kit-react, at a926ec8df5, both processors: with the tag the viewer reads and cannot write (gh-52948295554, gh-52948300774); with the tag left out of the package it writes and the check fails, as it should (gh-52949606412, gh-52949611603). Core 520 passed, clippy, portal and package checks passed; red with the tag not read or not written (gh-52948320830, gh-52948347550). Those two jobs did not run the apps' JavaScript checks, by a mistake in their command: running again (gh-52951037273, gh-52951060540).
- 2026-12-31T11:01Z checked: A sandboxed app with the line gets the file through the opener and can read it, not write, remove or replace it
- 2026-12-31T11:01Z The apps' and Files' JavaScript checks pass on both processors at a926ec8df5 (90 and 925 passed, one skipped each; gh-52951037273, gh-52951060540). Work pushed on kit/t2904-read-only-open; the kit and desktop workflows and the check on the image were not run.
- 2026-12-31T11:03Z Read by the coordinator and accepted for the 86th build. Left: the build's whole runs, and once on an image: open a file from Files in an app that only shows files, and see that it can neither change it nor see the file beside it.
- 2026-12-31T11:03Z assigned: kit-coordinator
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: the check on image 37: an app that only shows files cannot change one.
