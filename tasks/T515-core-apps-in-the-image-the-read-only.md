---
id: T515
title: Core apps in the image: the read-only installation and the step at sign-in that removes an older copy
status: in-progress
owner: our-apps agent
area: os
created: 2026-12-22
updated: 2026-12-23T15:00Z
---

## Goal

Our core apps ship inside the OS image as Flatpaks (D191), and the owner has chosen how the image's copy comes to run (D403): an account's copy that is not newer than the image's is deleted at sign-in, data kept.

This task builds that, in order:

- the read-only Flatpak installation in the image, built from our own freedesktop-sdk pin so that its files are the image's (the trial measured about 50 MiB of growth), holding the platform, its graphics extension, the framework extension (D402) and a first app;
- the step at sign-in that deletes an account's copy of an app, a runtime or an extension when it is not newer than the image's, and never its data;
- the rule the store will keep, written where the apps coordinator builds against it.

It waits for a first app of ours that exists as a Flatpak, and for where apps are served from (T245, point B).

## Done when

- [ ] An image with the read-only installation: its size, the installer's size, and a new account starting an app with no network, on both architectures
- [ ] A real update between two images whose app versions differ: the newer runs after sign-in, and the app's data is there
- [ ] Going back to the older image: the older copy runs, nothing fails
- [ ] The sign-in step's time measured with ten apps in the account; a test that it never removes data
- [ ] The apps and desktop coordinators told what the store must keep to

## Log

- 2026-12-23T12:38Z Coordinator: found while building the apps service (T807): to tell whether a source's build is newer than the image's own copy, two things are needed. The image's copy keeps the date it was published with, not the build's fixed date; and Flatpak's library gives the date of the source's newest build (a small addition beside T782's). Until then the service says it does not know
- 2026-12-23T14:44Z assigned: our-apps agent
- 2026-12-23T14:44Z Coordinator: started for the night of 2026-12-23 as a written design, together with T527, since both decide what an app of ours is on the image. No build before the page is read. The first half of T527 (an app under one of our ids that does not come from the image does not start) needs no signed source, and the desktop's T609 waits for it.
- 2026-12-23T14:44Z started: reading for the design page: the image's installation, the step at sign-in, reserved ids
- 2026-12-23T15:00Z Tried with stock Flatpak 1.18.6 on a small stand-in (ten small apps, their runtime): the installation can be made offline, as a build does.
  - A piece keeps the date it was exported with when it is installed.
  - Flatpak lists, reads and starts the apps with the repository's copy of the files left out.
  - Next: what the step at sign-in costs, and what a cut leaves.
