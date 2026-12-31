---
id: T2831
title: An open app keeps its pictures when the framework is updated under it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T00:44Z
---

## Goal

An app can be open while the framework it uses is updated. Flatpak then starts the newest picture helper beside the app's older framework, because a smaller sandbox always gets the newest files of an extension.

A newer helper is welcome: it has the latest repairs to the decoders. It must only still understand the older framework.

This is needed before the framework's package gets a number of its own. While each commit is its own branch, it cannot happen. Found by the OS coordinator (T2783); read, not tried.

## Done when

- [ ] Written down: within one number of the framework, a newer picture helper answers an older framework's request in the same way
- [ ] A check starts the newest helper with the request of the first framework of the number, and is red when the request or the answer changes
- [ ] An open app shows pictures before, during and after an update of the framework, tried in a Flatpak
