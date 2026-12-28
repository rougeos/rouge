---
id: T1835
title: Portal: the front end at its newest release, before the base brings it
status: done
owner: t1701-portal
area: os
created: 2026-12-26
updated: 2026-12-27T03:55Z
parent: T1693
---

## Goal

The program that hands files, pictures of the screen and other things to sandboxed apps (the portal's front end) comes from the base, at 1.22.1. Its project has released 1.22.2 with repairs of its own.

The base takes it over with its next release, which has no date (T1693). We build the front end ourselves at 1.22.2 until then.

## Done when

- [x] The front end in the image is 1.22.2, built from its pinned source with the base's options, and nothing else of the image changes
- [x] The portal's checks and the sound's are green on the image
- [x] T1693 says when this element may go again

## Log

- 2026-12-26T23:08Z started
- 2026-12-26T23:08Z Started: the front end at 1.22.2 as an element of ours, on base/portal-1222.
- 2026-12-26T23:08Z Given to the agent that built this element for T1701. Pushed with an image build first; the pin of the base stays as it is.
- 2026-12-26T23:10Z Pushed base/portal-1222 with the element at 1.22.2; its first full build is running. Local checks passed: own-elements, license texts, service-check sources. No interface, unit or portals.conf change between the two releases.
- 2026-12-27T00:14Z First full build read (run 52022921358, x86_64).
  - The product image differs from main's at the same base only in the portal's own 6 programs, and a copy of its licence texts under our folder. Translations, unit files, modes and every other path are the same.
  - Green but for one step of the machine tests, which the OS coordinator has traced to the test itself (repaired on base/joint-8).
  - The branch goes into joint-8, whose full run holds the repaired test.
- 2026-12-27T00:14Z checked: The front end in the image is 1.22.2, built from its pinned source with the base's options, and nothing else of the image changes
- 2026-12-27T00:14Z blocked: Reported to the OS coordinator: the branch goes into joint-8; the image checks are complete with that run.
- 2026-12-27T00:14Z checked: T1693 says when this element may go again
- 2026-12-27T00:26Z In the eighth joint branch (local). Run 52022921358 is green but for LV1, which was the test's own fault: it noted a time with a second program that the same order could end. Repaired in the joint branch.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T03:55Z unblocked
- 2026-12-27T03:55Z checked: The portal's checks and the sound's are green on the image
- 2026-12-27T03:55Z done

## Result

On main with the eighth joint branch. The portal's and the sound's checks are green on the image, in one full run.
