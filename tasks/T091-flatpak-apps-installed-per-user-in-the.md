---
id: T091
title: Flatpak apps installed per user, in the user's folder (D167, second piece)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T23:42Z
---

## Goal

Second in the order the owner chose for the OS work (D167). Apps are Flatpaks, installed per user inside the user's own encrypted folder, under its apps directory; nothing is installed system-wide by a user, and an app's data is in its own folder there (spec 03, D21 and the layout decisions it lists). The image has no Flatpak today. Bring it: Flatpak and what it needs as elements of the image, set up so that a signed-in user's installation and app data live in that user's folder, and prove it with real apps from Flathub on both architectures. First step is a short plan for the coordinator: what the image lacks (Flatpak itself, its portals, bubblewrap, a D-Bus session, what freedesktop-sdk already provides), how the per-user location is set and what breaks with it, what needs a desktop and what can be proven without one, and the tests.

## Done when

- [ ] Plan reviewed by the coordinator
- [ ] Flatpak is in the image as elements, on x86_64 and aarch64
- [ ] A signed-in user installs an app from Flathub into their own folder and runs it; nothing is written outside the folder; a second user does not see it; tested in a VM in every build
- [ ] A graphical app from Flathub draws on the lab desktop under the test compositor
- [ ] Spec 03 says what was built and what is left

## Log

- 2026-12-17T23:42Z started
- 2026-12-17T23:42Z Started with the plan only (a read-only agent; no build, no branch yet), while graphics, account storage and the build-time work are still in flight
