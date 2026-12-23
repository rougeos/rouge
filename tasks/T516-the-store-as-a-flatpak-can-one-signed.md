---
id: T516
title: The store as a Flatpak: can one signed app be given the right to install, safely (D191's second trial)
status: in-progress
owner: t516 agent
area: os
created: 2026-12-22
updated: 2026-12-23T12:21Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

D191 leaves one trial: can the app store ship as one signed Flatpak that is given more than any other app (the right to install into the account's Flatpak installation), safely?

The owner leaned to a Flatpak 'if it's easy to give a given flatpak (signed) more permissions'. The mechanism would be the permission ceiling's list in the image (D184, D190): one more line for one app id.

To try, on the image in a VM, with a stand-in app: what the store needs to reach to install, update and remove an app for the account; whether that can be given to one app id without giving it the person's whole folder; what an app that takes the store's name or its files could do; and what remains if the account removes the store's update (the image's copy, by D403).

It waits until the apps coordinator starts the store.

## Choice

How the App Store installs apps: three choices of yours.

The design is ready. The store is an ordinary sandboxed app. It cannot install anything itself: it asks one small service of the system, and the service checks where every piece comes from. A store broken by a bad update, or fooled by a page it shows, can then only ask.

a) Does the system ask you at each install?
Lean: yes. A small sheet drawn by the desktop, not by the store, with the app's name, maker and size and one button. Without it, a broken store could fill your account with apps from our sources without a word.

b) Do apps update by themselves, the store too?
Lean: yes, in the background. An update that wants more permissions asks you, as at first start.

c) May a person add another app source, or open a downloaded app file?
Lean: not in the first release. Flathub's catalogue and our own source are there from the start. The command line keeps working for developers.

The part that only reads (what is installed, what an app would get) is being built now and does not depend on your answer.

1. Yes to all three leans (Recommended)
2. Like a), but no sheet: the store's own Install button is enough
3. I answer point by point

## Done when

- [ ] What the store must reach, shown with a stand-in that installs, updates and removes an app
- [ ] The narrowest grant that allows it, as a line of the ceiling, with a test that another app id does not get it
- [ ] What an impostor could do, tried
- [ ] The answer put to the owner and to the apps coordinator; Q212 updated

## Log

- 2026-12-23T12:09Z assigned: t516 agent
- 2026-12-23T12:09Z Coordinator: started, since the App Store has begun and installing waits for this. Stage 1 is a design by reading only: the store with write access, with Flatpak's own host service, with one small service of ours that decides, or in the image outside the sandbox. Stage 2 is the trial in a VM once the design is answered
- 2026-12-23T12:09Z started
- 2026-12-23T12:11Z Read the task, the nine decisions, spec 03, the ceiling, the service guide and the caller check. Now reading Flatpak's source for each claim: installs, transactions, the portal, the host service.
- 2026-12-23T12:19Z Reading done. The design is being written in the untracked build/t516/design.md. The small service holds as the form, with conditions found by trying to break it.
- 2026-12-23T12:19Z Stage 1 is written: the design in the untracked build/t516/design.md. By reading only, nothing was run.
  - The form: a sandboxed store that calls one small service of ours, which decides; the desktop asks for the person's yes.
  - It holds under five conditions, among them T527's start rule before the store gets any line, and updates made by the service and not by the store.
  - The same service would hold the code of T515, T770 and T782.
  - Open: three questions for the owner, some for the desktop and the apps, and what only a trial can show.
- 2026-12-23T12:20Z blocked: The coordinator's answer on the stage 1 design, before the trial in a VM
- 2026-12-23T12:21Z asked: How the App Store installs apps: three choices of yours. The design is ready. The store is an ordinary sandboxed app. It cannot install anything itself: it asks one small service of the system, and the service checks where every piece comes from. A store broken by a bad update, or fooled by a page it shows, can then only ask. a) Does the system ask you at each install? Lean: yes. A small sheet drawn by the desktop, not by the store, with the app's name, maker and size and one button. Without it, a broken store could fill your account with apps from our sources without a word. b) Do apps update by themselves, the store too? Lean: yes, in the background. An update that wants more permissions asks you, as at first start. c) May a person add another app source, or open a downloaded app file? Lean: not in the first release. Flathub's catalogue and our own source are there from the start. The command line keeps working for developers. The part that only reads (what is installed, what an app would get) is being built now and does not depend on your answer. (1: Yes to all three leans (Recommended); 2: Like a), but no sheet: the store's own Install button is enough; 3: I answer point by point)
