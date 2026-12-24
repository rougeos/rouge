---
id: T1138
title: Apps that need a second name on the bus: LibreOffice does not start
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T00:52Z
parent: T277
---

## Goal

An app from Flathub that needs a second name on the session bus starts and works, or the person is told why it cannot.

Found on our image on 2026-12-24 (T1071): LibreOffice does not start. No window, no message, and it ends as if all were well. Its package keeps itself to one copy by owning the name `org.libreoffice.LibreOfficeIpc0`. Our rules let an app own its own id, names below it, and the player names its package declares (D408), and nothing else. Without that one step LibreOffice opens and works.

In the metadata of Flathub's 4,224 apps, about 90 declare such a name. Not known: how many of them fail without it, and how.

## Done when

- [ ] Each of the about 90 names is sorted by what it is for: one copy only, a service others call, a status item, a device, another program's name
- [ ] The most used of these apps are tried on the image with the name refused and with it given: starts, works, or loses something, and what
- [ ] The ways are compared (names a package declares, less a protected list; names of the same maker; a list in the image), with what each lets one app do to another
- [ ] The owner has one question with a recommendation, and LibreOffice starts once it is answered

## Log

- 2026-12-24T00:40Z From T1071: Firefox 162.0.2 (Flathub, aarch64) showed its crash reporter at every start, four of four, on the TEST image of run 51387649102 in a VM without a graphics card. The reason is not known.
- 2026-12-24T00:40Z started
- 2026-12-24T00:41Z Read the rules and the lists. By my own reading of Flathub's 4,224 apps: 212 ask to own a name, 126 of them a player's; the rest are being sorted.
  - Making a VM from the newest aarch64 TEST image (main at 54f3f3153, run 51463178689). All three build slots are taken at the moment; the download needs none, and the reading goes on meanwhile.
- 2026-12-24T00:52Z The names are sorted by reading (packaging and sources): of the 95 apps that ask for a name outside their id and the players', about half ask only to keep the app to one copy, some 23 for a tray icon, 12 for parts of their own, and a few for a service, a sound card or another program's name.
  - The first wait for a build slot was about 4 minutes; the disk is being made now. Next: the trials in the VM.
