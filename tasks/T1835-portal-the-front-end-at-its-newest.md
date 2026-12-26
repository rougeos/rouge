---
id: T1835
title: Portal: the front end at its newest release, before the base brings it
status: in-progress
owner: t1701-portal
area: os
created: 2026-12-26
updated: 2026-12-26T23:10Z
parent: T1693
---

## Goal

The program that hands files, pictures of the screen and other things to sandboxed apps (the portal's front end) comes from the base, at 1.22.1. Its project has released 1.22.2 with repairs of its own.

The base takes it over with its next release, which has no date (T1693). We build the front end ourselves at 1.22.2 until then.

## Done when

- [ ] The front end in the image is 1.22.2, built from its pinned source with the base's options, and nothing else of the image changes
- [ ] The portal's checks and the sound's are green on the image
- [ ] T1693 says when this element may go again

## Log

- 2026-12-26T23:08Z started
- 2026-12-26T23:08Z Started: the front end at 1.22.2 as an element of ours, on base/portal-1222.
- 2026-12-26T23:08Z Given to the agent that built this element for T1701. Pushed with an image build first; the pin of the base stays as it is.
- 2026-12-26T23:10Z Pushed base/portal-1222 with the element at 1.22.2; its first full build is running. Local checks passed: own-elements, license texts, service-check sources. No interface, unit or portals.conf change between the two releases.
