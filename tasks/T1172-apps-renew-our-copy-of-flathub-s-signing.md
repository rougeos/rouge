---
id: T1172
title: Apps: renew our copy of Flathub's signing key before June 2027
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-26T01:00Z
---

## Goal

The image carries Flathub's signing key, so that an account can install apps from there. The key that Flathub publishes today ends on 2027-06-14.

After that day an image with the old copy may refuse every new app and update from Flathub.

Our copy is renewed when Flathub publishes the next key, at the latest in May 2027.

## Done when

- [ ] The image has Flathub's new key, and an install from Flathub works with it
- [x] A check fails the build when the key in the image has less than 60 days left

## Log

- 2026-12-25T21:28Z A check is written (os/tools/key-days, on base/small-checks): the lint job reads the keys in each image and fails when one has fewer than 60 days left. On the test PC's image today: until 2027-06-14, 170 days; with a limit of 200 it fails and says so. It lands with the next small build.
- 2026-12-25T22:25Z The check works in a run (51854250778): in all three images Flathub's key lasts until 2027-06-14, 170 days. A build fails when 60 days or fewer are left.
  - It lands together with the next piece that needs a full run (T1562), so that no full run is spent on it alone.
- 2026-12-26T01:00Z checked: A check fails the build when the key in the image has less than 60 days left
- 2026-12-26T01:00Z The check is on main: a build fails when Flathub's key in the image has 60 days or less left. The key lasts until 2027-06-14; the new key itself waits until Flathub has one.
