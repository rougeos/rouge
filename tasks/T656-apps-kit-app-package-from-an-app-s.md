---
id: T656
title: Apps: kit-app package, from an app's folder to what its package is built from
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T06:39Z
---

## Goal

The packaging step of an app on the framework, planned in the app skeleton's proposal (T244) and not built: `kit-app package`.

The base system's delivery work (T245) needs it next: the framework ships as one shared extension over the stock platform (D402), in the native format from our own source (D406), and a first app is needed to prove the path.

It turns an app's folder into what the package is built from: the manifest, the desktop entry, the metadata, the icon and the catalogs, all from the app's one declaration, so that nothing is written twice.

## Done when

- [ ] The form of what the step writes is agreed with the base system's coordinator, in the proposal, before it is built `kit-app package` writes it for the template app and for one real app, and a check compares it with the declaration The base system's side builds a package from it with a test key, installs it on the image, and the app opens

## Log

- 2026-12-23T06:39Z started
