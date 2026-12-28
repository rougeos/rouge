---
id: T1138
title: Apps that need a second name on the bus: LibreOffice does not start
status: done
owner: t1138-app-names
area: os
created: 2026-12-24
updated: 2026-12-27T13:01Z
parent: T277
---

## Goal

An app from Flathub that needs a second name on the session bus starts and works, or the person is told why it cannot.

Found on our image on 2026-12-24 (T1071): LibreOffice does not start. No window, no message, and it ends as if all were well. Its package keeps itself to one copy by owning the name `org.libreoffice.LibreOfficeIpc0`. Our rules let an app own its own id, names below it, and the player names its package declares (D408), and nothing else. Without that one step LibreOffice opens and works.

In the metadata of Flathub's 4,224 apps, about 90 declare such a name. Not known: how many of them fail without it, and how.

## Choice

You asked why some apps need a second name, what they get from it, and how an app can have another name than its Flatpak id. Which extra names may an app use?

**Two different kinds of name.** The Flatpak id is the label on the package; whoever packages the app chooses it. The other name is one a running program asks for. Every person has a switchboard, the bus, over which programs send each other messages. A program tells it "I am the one called X", and messages for X then go to that program. Only one program can hold a name at a time. The name is written in the program's own code, often years before Flatpak existed, so the two need not match.

**LibreOffice as the example.** Its package is called `org.libreoffice.LibreOffice`. Its code asks for `org.libreoffice.LibreOfficeIpc0`. When you open a second document, the new start finds that name taken, hands the document to the LibreOffice that is already open, and ends.

**What apps get from it.** 95 of Flathub's 4,224 apps ask for such a name:
- about half, to stay a single copy, as LibreOffice does
- about 23, for an icon in the menu bar
- about 12, because the app is several programs that call each other
- a few to offer a service, use a sound card or go by another program's name

**Why it fails here.** Flatpak puts a guard between an app and the switchboard. Ours lets an app use only its own id and names below it. LibreOffice gets a no, takes it for a fault and quits without a word. Six of the 22 apps we tried do not open for this reason.

**Why not simply say yes to all.** The name is how other programs find an app. In our trial another app could take LibreOffice's name first, and would then have received what was meant for it. Usual Linux allows this.

My recommendation: a name that begins with the app's own id is given at once, which starts LibreOffice. Any other name comes from a short list in the OS that ties it to one app; it would begin with 13 apps. An app we have not listed stays broken until an OS update, and the desktop will say that it could not open.

Three things stay refused in each choice: being the computer's password store, taking a sound card for itself, and all of KDE's names at once.

1. Names that begin with the app's own id at once, any other from our list (Recommended)
2. Only names from our list
3. Names of the same maker's web domain at once
4. Every name the app asks for, but for a protected list

Lean: 1

## Answer

- 2026-12-27T03:11Z option 1: Names that begin with the app's own id at once, any other from our list (Recommended)

## Done when

- [x] Each of the about 90 names is sorted by what it is for: one copy only, a service others call, a status item, a device, another program's name
- [x] The most used of these apps are tried on the image with the name refused and with it given: starts, works, or loses something, and what
- [x] The ways are compared (names a package declares, less a protected list; names of the same maker; a list in the image), with what each lets one app do to another
- [x] The owner has one question with a recommendation, and LibreOffice starts once it is answered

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
- 2026-12-26T12:12Z answered: Explain the problem better. Why do some apps need this? What do they get from it? How does it even work under the hood... like how can an app have a different name than its flatpak ID?
- 2026-12-26T12:13Z asked: You asked why some apps need a second name, what they get from it, and how an app can have another name than its Flatpak id. Which extra names may an app use? **Two different kinds of name.** The Flatpak id is the label on the package; whoever packages the app chooses it. The other name is one a running program asks for. Every person has a switchboard, the bus, over which programs send each other messages. A program tells it "I am the one called X", and messages for X then go to that program. Only one program can hold a name at a time. The name is written in the program's own code, often years before Flatpak existed, so the two need not match. **LibreOffice as the example.** Its package is called `org.libreoffice.LibreOffice`. Its code asks for `org.libreoffice.LibreOfficeIpc0`. When you open a second document, the new start finds that name taken, hands the document to the LibreOffice that is already open, and ends. **What apps get from it.** 95 of Flathub's 4,224 apps ask for such a name: - about half, to stay a single copy, as LibreOffice does - about 23, for an icon in the menu bar - about 12, because the app is several programs that call each other - a few to offer a service, use a sound card or go by another program's name **Why it fails here.** Flatpak puts a guard between an app and the switchboard. Ours lets an app use only its own id and names below it. LibreOffice gets a no, takes it for a fault and quits without a word. Six of the 22 apps we tried do not open for this reason. **Why not simply say yes to all.** The name is how other programs find an app. In our trial another app could take LibreOffice's name first, and would then have received what was meant for it. Usual Linux allows this. My recommendation: a name that begins with the app's own id is given at once, which starts LibreOffice. Any other name comes from a short list in the OS that ties it to one app; it would begin with 13 apps. An app we have not listed stays broken until an OS update, and the desktop will say that it could not open. Three things stay refused in each choice: being the computer's password store, taking a sound card for itself, and all of KDE's names at once. (1: Names that begin with the app's own id at once, any other from our list (Recommended); 2: Only names from our list; 3: Names of the same maker's web domain at once; 4: Every name the app asks for, but for a protected list)
- 2026-12-26T23:18Z The Flatpak coordinator reports a LibreOffice that starts on the test PC under our rules without a second name: its makers' own build in a different package. Not checked by the coordinator.
  - The question stands as it is. Flathub's LibreOffice still asks for the name, and so do the other apps on the list.
- 2026-12-27T03:11Z answered: option 1 (Names that begin with the app's own id at once, any other from our list (Recommended))
- 2026-12-27T03:22Z The owner decided it (D414): a name that begins with the app's own id is given at once, any other only by a list in the OS, which begins with 13 apps.
  - Next: the change to our patch of Flatpak, the list, and LibreOffice started on an image without a workaround.
- 2026-12-27T03:23Z assigned: t1138-app-names
- 2026-12-27T03:26Z assigned: t1138-app-names
- 2026-12-27T03:26Z Building D414 on base/app-names (from main): the two halves in the ceiling patch, the list, image tests.
- 2026-12-27T03:34Z Built and pushed (007959921 on base/app-names): the rule and the list in patch 0003, lint, TEST list, docs, F9 checks. Tried on the Linux machine with the built Flatpak: every expected name given or refused. Run 52051210399 started. Left: the run, LibreOffice by hand.
- 2026-12-27T03:45Z LibreOffice 26.8 from Flathub with the built Flatpak and a strict ceiling, headless on the Linux machine: first start stays up and holds its name, a second start with a document hands over and ends well; with the name taken away it ends at once (rc 1), as recorded before. A windowed start on our image is still to do.
- 2026-12-27T04:12Z Run 52051210399: F25 passed, F9 red by the test's own fault (the test apps' names lay under the installed org.rouge.Test, so the rule refused them as it should). Reproduced, test apps renamed, committed. Review points repaired, committed. Waiting for main's images before one push.
- 2026-12-27T05:26Z Merged main and pushed once (16b2cc8f0, run 52062606156, [image] [accounts]), with T1916 and T1958.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:11Z Run 52062606156: F9 passed (with F25 and F26). Red: F12 (expected list lacked the new mount point; test fixed, committed, not pushed) and S-C in the accounts stress part, which this branch does not touch.
- 2026-12-27T07:17Z Accepted by the coordinator; lands with the tenth joint branch.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z blocked: On main. Left: LibreOffice with a window, on the published image on the test PC.
- 2026-12-27T13:01Z checked: The owner has one question with a recommendation, and LibreOffice starts once it is answered
- 2026-12-27T13:01Z done

## Result

An app may use the names that begin with its own id; any other name only from our list (D414).
On the published image 1.20261227.6703, on the test PC, with LibreOffice from Flathub:
- The first start opens its window and holds its name.
- A second start with a document hands it to the running program and ends well in under a second.
- The document was changed, saved as Word and read from outside the app: whole, with the change in it.
- After closing, no process and no name is left.
