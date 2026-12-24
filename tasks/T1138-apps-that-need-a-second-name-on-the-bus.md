---
id: T1138
title: Apps that need a second name on the bus: LibreOffice does not start
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:01Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T277
---

## Goal

An app from Flathub that needs a second name on the session bus starts and works, or the person is told why it cannot.

Found on our image on 2026-12-24 (T1071): LibreOffice does not start. No window, no message, and it ends as if all were well. Its package keeps itself to one copy by owning the name `org.libreoffice.LibreOfficeIpc0`. Our rules let an app own its own id, names below it, and the player names its package declares (D408), and nothing else. Without that one step LibreOffice opens and works.

In the metadata of Flathub's 4,224 apps, about 90 declare such a name. Not known: how many of them fail without it, and how.

## Choice

Which extra names may an app from Flathub use?

Programs find each other by name. Today an app may use only the name made from its own id. 95 of Flathub's 4,224 apps ask for another one.

We tried 22 of them on our image. Six do not open without it: LibreOffice, gThumb, BleachBit, Gopeed, Virtual Machine Manager and KDE's calendar. LibreWolf, Zen and Zotero open, but a link from another app fails. Most of the others lose nothing.

I recommend this: a name that begins with the app's own id is given at once, which starts LibreOffice. Any other name comes from a short list in the OS that ties it to one app. The list would begin with 13 apps.

What it costs: an app we have not listed stays broken until an OS update. The desktop will say that it could not open, instead of nothing.

Giving every app the names it asks for would help 65 apps at once. But in our trial another app could then take LibreOffice's place.

Three things stay refused in each choice: being the computer's password store, taking a sound card for itself, and all of KDE's names at once.

1. Names that begin with the app's own id at once, any other from our list (Recommended)
2. Only names from our list
3. Names of the same maker's web domain at once
4. Every name the app asks for, but for a protected list

## Done when

- [x] Each of the about 90 names is sorted by what it is for: one copy only, a service others call, a status item, a device, another program's name
- [x] The most used of these apps are tried on the image with the name refused and with it given: starts, works, or loses something, and what
- [x] The ways are compared (names a package declares, less a protected list; names of the same maker; a list in the image), with what each lets one app do to another
- [ ] The owner has one question with a recommendation, and LibreOffice starts once it is answered

## Log

- 2026-12-24T00:40Z From T1071: Firefox 162.0.2 (Flathub, aarch64) showed its crash reporter at every start, four of four, on the TEST image of run 51387649102 in a VM without a graphics card. The reason is not known.
- 2026-12-24T00:40Z started
- 2026-12-24T00:41Z Read the rules and the lists. By my own reading of Flathub's 4,224 apps: 212 ask to own a name, 126 of them a player's; the rest are being sorted.
  - Making a VM from the newest aarch64 TEST image (main at 54f3f3153, run 51463178689). All three build slots are taken at the moment; the download needs none, and the reading goes on meanwhile.
- 2026-12-24T00:52Z The names are sorted by reading (packaging and sources): of the 95 apps that ask for a name outside their id and the players', about half ask only to keep the app to one copy, some 23 for a tray icon, 12 for parts of their own, and a few for a service, a sound card or another program's name.
  - The first wait for a build slot was about 4 minutes; the disk is being made now. Next: the trials in the VM.
- 2026-12-24T01:31Z The VM is up and the trials go on (aarch64 TEST image of main at 54f3f3153).
  - LibreOffice 26.8 with the name refused: ends after 1.6 s with exit code 1, no window; with the name given it opens in 2.4 s and a second start goes to the copy that runs.
  - LibreWolf, with its name refused, opens; a second start (as a link from another app is) says that it is already running but not responding. With the name given the second start opens a window of the first.
  - Firefox 162 ends at the start in most tries, and no rule of ours for apps is the cause: it does so with the whole list of permissions opened too. The crash is in the font library of its platform (25.08), and with the image's fonts hidden from it Firefox lived 5 times of 5. Zen, on the same platform, ends too; LibreWolf, on 26.08, does not.
- 2026-12-24T01:48Z Sixteen more apps tried, each with its name refused and given.
  - Do not open without the name: BleachBit and gThumb, no window and no message, exit code 1 in half a second to three seconds. The virtual machine manager shows an error window that names no cause.
  - Open, but a link or a file handed over from another app ends in "already running, but is not responding": LibreWolf, Zen, Zotero (the Firefox family).
  - Open and work the same either way: Obsidian, KeePassXC, Nextcloud, File Roller, darktable, Rufin, GitButler, Evince. Lumo opens a second copy of itself instead of one.
  - The clock opens, but its part that rings alarms is not reached.
  - Proton VPN does not start either way: it needs the network manager, which apps are refused (D190, D412).
  - Firefox's crash is found: the image's font cache is also offered under the names of older versions of the font library, and the platform 25.08 reads it and crashes. Without those links Firefox lived 6 of 6 and Zen 3 of 3.
- 2026-12-24T01:53Z The VM is stopped and its slot given back, after 40 minutes.
  - Three more apps: Gopeed ends at once without its name and works with it. The KDE calendar opens no window without the names of its own services and works with them. FluffyChat ends either way, for want of a password store.
  - Next: the page with the choices, and the table of names.
- 2026-12-24T01:55Z The page for the owner and the table of names are ready for the coordinator to read. They are not tracked.
  - The recommendation: names that begin with the app's own id are given at once, LibreOffice's among them, and any other name comes from a list in the OS that ties it to one app.
  - Not tried: any app that exists only for x86_64 (Steam, Zoom, Thunderbird ESR, Enpass), a real sound card, and a tray icon, which our desktop does not have yet.
- 2026-12-24T01:55Z checked: Each of the about 90 names is sorted by what it is for: one copy only, a service others call, a status item, a device, another program's name
- 2026-12-24T01:55Z checked: The most used of these apps are tried on the image with the name refused and with it given: starts, works, or loses something, and what
- 2026-12-24T01:55Z checked: The ways are compared (names a package declares, less a protected list; names of the same maker; a list in the image), with what each lets one app do to another
- 2026-12-24T02:01Z asked: Which extra names may an app from Flathub use? Programs find each other by name. Today an app may use only the name made from its own id. 95 of Flathub's 4,224 apps ask for another one. We tried 22 of them on our image. Six do not open without it: LibreOffice, gThumb, BleachBit, Gopeed, Virtual Machine Manager and KDE's calendar. LibreWolf, Zen and Zotero open, but a link from another app fails. Most of the others lose nothing. I recommend this: a name that begins with the app's own id is given at once, which starts LibreOffice. Any other name comes from a short list in the OS that ties it to one app. The list would begin with 13 apps. What it costs: an app we have not listed stays broken until an OS update. The desktop will say that it could not open, instead of nothing. Giving every app the names it asks for would help 65 apps at once. But in our trial another app could then take LibreOffice's place. Three things stay refused in each choice: being the computer's password store, taking a sound card for itself, and all of KDE's names at once. (1: Names that begin with the app's own id at once, any other from our list (Recommended); 2: Only names from our list; 3: Names of the same maker's web domain at once; 4: Every name the app asks for, but for a protected list)
