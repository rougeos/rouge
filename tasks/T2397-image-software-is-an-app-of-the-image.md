---
id: T2397
title: Image: Software is an app of the image, started from the launcher
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T14:25Z
parent: T508
---

## Goal

Software is the app in which a person looks for apps and installs them. The owner approved its first version on 2026-12-28.

This task is the base system's half: its element, its entry, its place in the image, the helper that reads a catalogue, and the test. It follows os/docs/apps.md, with Settings (T2387) as the model.

Apps brings the app itself (T508), and Kit takes it into the desktop's build. What it needs from the apps service is T516 and T2377.

Software asks the service for everything. It opens no source's folder by itself.

## Done when

- [ ] Software is built from apps/software into the test and development images, as Settings is
- [ ] It opens from the launcher, shows the catalogue through the apps service, and holds no right of its own to install
- [ ] The helper that reads a catalogue is in the image for both kinds of processor (T2069)
- [ ] Test G7 opens it on an image and reads the picture
- [ ] It is on the test PC

## Log

- 2026-12-28T14:16Z started
- 2026-12-28T14:17Z Read how Software could enter the image: the packaged form needs the image's own Flatpak installation (T515, second stage), which is not built yet. No element work started; the coordinator has the findings.
- 2026-12-28T14:24Z Settled with Apps: this element, and not the packaging tool, adds Software's one request to its package (the apps service's socket, read only), before signing.
  - The build stops if the tool writes any other right than it does today. The image's own grant for this app comes with T516.
- 2026-12-28T14:25Z Changed after Kit's answer: Software's request for the apps service is declared by the app and written by the packaging tool (T2400), so that nothing edits a package once it is made and checked. The element adds nothing to it. The image's own grant stays as it was.
