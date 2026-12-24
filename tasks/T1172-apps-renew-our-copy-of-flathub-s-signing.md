---
id: T1172
title: Apps: renew our copy of Flathub's signing key before June 2027
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:01Z
---

## Goal

The image carries Flathub's signing key, so that an account can install apps from there. The key that Flathub publishes today ends on 2027-06-14.

After that day an image with the old copy may refuse every new app and update from Flathub.

Our copy is renewed when Flathub publishes the next key, at the latest in May 2027.

## Done when

- [ ] The image has Flathub's new key, and an install from Flathub works with it
- [ ] A check fails the build when the key in the image has less than 60 days left
