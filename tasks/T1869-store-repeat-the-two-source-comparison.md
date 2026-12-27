---
id: T1869
title: Store — Repeat the two-source comparison with the installed catalog reader
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:30Z
parent: T1766
---

## Goal

OS T1765 landed in 29d4c7774. T1761 observed text and icons from a previous catalog after a source changed its address. Repeat the controlled two-source check with the service’s new supplier mark and the T1819 Store caller.

Prepare an offline probe for an isolated TEST account using the T1761 generated sources. Keep signed fixture data and service output private. Coordinate the image with Apps before any guest work. Never change a live account or install an app.

## Done when

- [ ] Use the current Kit List and Watch reader and the Store’s actual decision about whether a listing is usable. Check an unknown or old origin, a matching origin, a changed address, a failed refresh, refresh with unchanged catalog content and a steady second source. Include a delayed reading across reconnect.
- [ ] Confirm which text, icons, saved results and Install offers a person could use at each step. Count refresh attempts and check a second reader. Keep the offline results separate from the installed observations. Report the exact tested revisions, a bounded replay and any gaps.

## Log

- 2026-12-27T00:24Z started
- 2026-12-27T00:26Z Pinned d223e9213 and confirmed its Kit packages and OS service source match 29d4c7774. Preparing a two-source offline run with the T1761 generated text and icons.
  - The probe will allow List, Watch and Refresh on a private fixture. A separate controller replay will use generated Look answers to check offer eligibility without sending Install.
- 2026-12-27T00:27Z OS offered the next test PC slot on the new main image. I requested one short offline script for review, using generated sources and a disposable test account. No additional VM on the Mac while memory is tight.
- 2026-12-27T00:30Z The installed service accepts only sources named by the image. Adding a pair of test sources to a user account cannot exercise this path. OS offered its isolated T1765 image test instead. I requested one caller and expected output for that check.
- 2026-12-27T00:30Z The pinned Store and Kit reader ran against two generated sources, including the previous supplier after a change of address. I am checking the result with an earlier List held across reconnect.
  - The service reads the image source set only. OS confirms that a private pair in the test account cannot exercise this case on the existing desktop. I am checking the T1765 image fixture as the installed route.
