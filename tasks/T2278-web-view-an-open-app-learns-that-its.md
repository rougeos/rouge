---
id: T2278
title: Web view: an open app learns that its engine was repaired
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T01:58Z
parent: T1662
---

## Goal

The web engine becomes a package of its own that every app with a web view shares (T1662). A repair of it arrives by itself, also while such an app is open. The open app keeps the engine it was started with until it is started again.

So a browser that stays open for a week runs an engine whose repair is long on the disk. The system's side says it in the store (the apps service). The app itself should know it too.

From the base's design (`os/docs/web-engine-delivery.md`, on its branch): where the package brings its lock file, the packaging system leaves a mark in the folder of the engine that the app sees. The app may read it as it is.

Begins once the package is on `main`.

## Done when

- [ ] An app with a web view is told that a newer engine is installed than the one it runs, without a permission and without a service of its own, shown with an installed test app on the image.
- [ ] The page for apps says what to do with it: finish what is under way, and offer to open the app again. Nothing closes by itself.
- [ ] On a computer without that file, and on macOS, nothing is said and nothing is read again and again.
