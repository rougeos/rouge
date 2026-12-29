---
id: T2597
title: Apps: a browser leads back into an app by the app's own link, and the system says which apps declare it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:02Z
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
- 2026-12-29T19:30Z The base's half is on base/app-links (c1cf34cdba): the portal lets an app's own link through to the desktop, and rouge-apps says which apps declare it. Not yet tried on an image; a trial on a hosted runner is under way. Kit: the contract is in os/docs/apps-service.md, 'Links(scheme)'.
- 2026-12-29T19:56Z Coordinator: the base's half is on base/app-links (c1cf34cdba), and Kit has its contract. An app's own link, such as example://, is put before the desktop each time, with the installed apps that declare it. Mail, telephone and the other common kinds stay closed until they are decided. Next: its run on an image (gh-52598566333), then both outside readings.
- 2026-12-29T19:56Z Trial on an image: 21 of 23 rows held. Open: the test app that should get its link noted nothing, though the portal said yes. Not ready to merge.
- 2026-12-29T19:57Z Coordinator: tried on a virtual machine, 21 of 23 checks hold. The two others are one fault: the portal says yes to the browser's link, but the app it leads to does not note it. The cause is looked for next. Nothing merges before that and both outside readings.
- 2026-12-29T20:02Z The two open rows: the test read the note with a program its test runtime does not have, so nothing was ever seen. The test is repaired; a new trial on an image follows.
