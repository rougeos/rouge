---
id: T2597
title: Apps: a browser leads back into an app by the app's own link, and the system says which apps declare it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T22:01Z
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
- 2026-12-29T20:47Z The kept answer for an app's own links (word 'links' in the answers service) is being written.
- 2026-12-29T20:50Z Coordinator: the person's yes is kept for each kind of link, not for each app (found by the desktop's coordinator). Otherwise an app's update could take a kind that belongs to another app, without a question.
- 2026-12-29T20:54Z The two rows were red by the test's own reading, not by the launch: tried again on an image, 23 of 23 hold, and on the image as it is the arrival rows are red. Added after review by the coordinator: bounds on what Links answers, and two more places that a sandboxed app must not write (F16). Their trial is running.
- 2026-12-29T20:55Z The design of the kept choice changed: one app for each kind of link, chosen by the person, not one yes for each app. So a kind that an app adds later is not handed to it unasked. Calls and tests are written; unit tests pass.
- 2026-12-29T20:58Z The kept choice is pushed on base/links-word (not merged). Unit tests and the source checks pass; a trial of the answers rows on an image is under way.
- 2026-12-29T21:04Z Coordinator: a browser's link now reaches the app that declares it, on an image (23 of 23 checks). Earlier the test itself could not read the app's note. Both outside readings have begun.
- 2026-12-29T21:11Z Coordinator: both outside readings are judged; review points are being repaired. The desktop's side has what it needs to go on.
- 2026-12-29T21:11Z Repairs of the review points started on the base's half
- 2026-12-29T21:16Z The trial of the last head holds: the link rows 23 of 23, the file rule's check 8 of 8. Next: both outside readings.
- 2026-12-29T21:17Z Coordinator: on the test image a link reaches the app that declares it (23 of 23 checks), and the lists that decide it are closed to apps (8 of 8). Review points are being repaired on top of that.
- 2026-12-29T21:19Z Base half: review points repaired, crate tests green and each new test seen red; image trial next
- 2026-12-29T21:28Z Trial of the answers rows on a test image with the branch's program: they pass, the new check of the kept choice among them. Not merged; the desktop's calls are written down for its side.
- 2026-12-29T21:29Z Coordinator: the kept choice is read and accepted for image 31. A person chooses one app for each kind of link; the choice holds for that install of the app alone, goes with the app when it is removed, and can be taken back in Settings.
  - A kind that an update of the app adds later is asked about anew. Tried on a test image, two people signed in: one never sees the other's choices.
- 2026-12-29T22:00Z Base half: review points repaired; trial gh-52620300603: G46 24/24 in 107 s, crate tests 185 passed, 1 ignored. Ready for the coordinator's reading
- 2026-12-29T22:01Z Coordinator: the review points are repaired, read and accepted for image 31 (test G46: 24 of 24 on the image of image 29). Two apps with names that begin alike can no longer stand in for each other: an app is named for a link only when the system would start that very app.
  - Next: the desktop's half, by its coordinator.
