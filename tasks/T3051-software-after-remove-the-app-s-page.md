---
id: T3051
title: Software: after Remove, the app's page offers Install again
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T15:07Z
parent: T851
---

## Goal

Open an installed app from Library, press Remove… and confirm. The app goes, but its page has no Install button, even a minute later. Going back and opening the app again shows it. Seen twice, with image 39 on arm64, 2027-01-01.

The page is to offer Install as soon as the app is gone and a source still has it. Where no source has it, the page says so.

## Done when

- [x] A test on the whole app shows Install after Remove, from Library and from Discover, and fails before the repair
- [ ] Seen on an installed image

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.
- 2027-01-01T12:20Z Cause: a page opened from Library had no sources' offers, and a page of an installed app had no chosen source, so after Remove nothing was looked up. The page now takes the source a press on the tile would. Tests on the whole app failed before; they fail the same on kit/t3039-app-page, and the change applies cleanly on it. 332 Software tests and types pass on the Mac.
- 2027-01-01T12:20Z checked: A test on the whole app shows Install after Remove, from Library and from Discover, and fails before the repair
- 2027-01-01T12:34Z Desktop 92 is merged into kit/t3051-after-remove (ed085c262a): 332 Software tests and types pass. A trial merge onto the joined page (kit/t3034-t3039-join, 666000423b) has no conflict, and there 349 tests and types pass. The hosted run on both processors was started again.
- 2027-01-01T13:02Z The one head with T3063 on top is kit/t3063-press.
- 2027-01-01T14:07Z Read by kit's coordinator and joined into desktop 92 (fbb27e418f), with T3052 and T3063
- 2027-01-01T14:07Z Kit has read it and joined it into desktop 92 (kit/joint-92, fbb27e418f).
- 2027-01-01T14:39Z Confirmed on x86_64 too, on the joined head (53148838178).
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
