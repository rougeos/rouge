---
id: T2597
title: Apps: a browser leads back into an app by the app's own link, and the system says which apps declare it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T19:01Z
---

## Goal

A person signs in to an app in their browser, and the page leads back into the app by a link of the app's own, such as `example://`. Nothing of that way back is built yet (D473).

This is the base's half. The desktop's half is T2596: the press, "Open Example?", and the question which app when two declare the same kind.

- The system's part lets such a link of a sandboxed app through to the desktop's service, and decides nothing itself. Files, folders and kinds of the system's own stay closed.
- The service that knows the apps says which installed apps declare a kind of link, and which source each came from.

It starts after image 26, which brings web links from apps (T2055).

## Done when

- [ ] A browser's press on a test app's own link reaches the app, on an image, and the same link from an app that is no browser does not
- [ ] With two test apps that declare one kind, the system names both, and none gets the link before the person chose
- [ ] A link to a file, to a folder or of a kind of the system's own is refused as before
- [ ] Both outside harnesses have read it before it merges

## Log

- 2026-12-29T11:24Z The kept choice of an app's own links goes to the service that keeps people's answers, together with the install it was made for. Agreed with the desktop's side; its half (T2596) starts after its seventy-second build.
- 2026-12-29T19:01Z started
- 2026-12-29T19:01Z The base's half is being written: the portal's front end and the apps service, with their tests.
