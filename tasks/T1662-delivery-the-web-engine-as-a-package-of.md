---
id: T1662
title: Delivery: the web engine as a package of its own, shared by the browser and the apps
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:05Z
parent: T1656
---

## Goal

The web engine reaches people as a package of its own, updated by itself, and the browser and every app with a web view use the same one.

Owner, 2026-12-26: "We'll probably want the webview component to be it's own flatpak base package that kit can then depend on for webview, and the browser through its kit package pick up the latest version."

It is delivered as the framework is: one Flatpak extension in our own source, beside com.rougeos.Platform.Kit.

An extension cannot ask for another one: Flatpak reads them from the app and from the platform only. So the tool that packages an app names the web engine too when the app uses a web view. A developer does nothing for it, and an app without a web view never downloads it.

Its branch is the number of the interface between the framework and the engine, not a commit. So a security update replaces it in place, and no app has to be built again.

## Done when

- [ ] The engine is an extension of its own in our source, for x86_64 and arm64, with a steady branch
- [ ] An app that uses the web view gets it at its install, and one that does not never has it
- [ ] A new engine arrives by itself without a new version of the browser or of an app, and is used at the next start
- [ ] What it takes on the disk is measured: for one account, for two, and while an old one is still open

## Log

- 2026-12-26T13:14Z Two things found while writing it: the apps service's word `restart` compares an app's own build only, so a new engine under an open browser is not seen today. And each account has its own copy of what its apps share.
- 2026-12-26T14:05Z Two more points of the desktop's page on the engine belong here.
  - An app that starts a smaller sandbox after its engine was updated would get the new engine's files under the old program. Flatpak's portal already holds the app's own build for this case; it would hold the engine's too. The trial of T1674 shows the app's own build is held: ten pages opened after the package was replaced ran the program that was open.
  - One copy of the engine for all accounts, before the browser is public (about 400 MB, most of it new with each repair). It is the same question as the 1.4 GB per account of T1017.
