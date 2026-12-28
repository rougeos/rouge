---
id: T2378
title: Delivery: the web engine is updated by the service itself, shown on an image
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T12:28Z
parent: T1662
---

## Goal

A person never has to update the web engine by hand. The apps service fetches a new one by itself, and the next start of an app uses it.

The unit tests of the service say so with stand-ins. The delivery test on an image (DL8) updates the engine with flatpak's own command, not through the service.

This task shows it on an image: a new engine is published in the test's source, nobody presses anything, and the service fetches it.

## Done when

- [ ] On an image, the apps service fetches a newer web engine by itself while an app with a web view is open; the app keeps its files, and its next start has the new engine.
- [ ] The same row is red once with the service's own update of the engine left out.
