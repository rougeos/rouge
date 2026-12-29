---
id: T482
title: Other toolkits' apps: our settings through the portal, and our colors in libadwaita apps behind a switch
status: queued
owner: t2395-grid-frame
area: kit
created: 2026-12-22
updated: 2026-12-29T02:29Z
---

## Goal

Build what the owner chose on T378 (D223): other toolkits' apps take our settings everywhere, and libadwaita apps take our colors behind a switch that starts off.

The owner, 2026-12-22: "Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first", and: "Color is fine to propagate."

The study (desktop/docs/proposals/other-toolkits-look.md) says what that needs: a backend for the settings portal, which our session lacks today (GTK apps wait for it at start), carrying our font and size, light or dark, the accent and the window buttons' side and order; a file Qt reads for its font and colors; and a stylesheet of about 45 lines made from our tokens for libadwaita, off by default and stepping aside under high contrast.

Queued behind the size study, whose answer may change how settings such as the font size and the scale are sent.

## Done when

- [ ] The settings portal's backend runs in our session and answers the settings every toolkit reads; a GTK app no longer waits for it at start (measured before and after).
- [ ] A libadwaita, a plain GTK 4, a GTK 3 and a Qt 6 app under our compositor show our font, our light or dark and the window buttons on our side, in pictures, Flatpak apps included (tried, not argued).
- [ ] The recoloring stylesheet is generated from kit/design's tokens, installed where libadwaita reads it only when the switch is on, off by default and off under high contrast.
- [ ] What the image must ship, as a task of area os or elements of our own, agreed with the base system's coordinator; read by both outside readers if any part can be reached by another local process.
- [ ] Checked by the coordinator on the image; on main.

## Log

- 2026-12-22T13:19Z From the base system's coordinator, 2026-12-22, read on the development image:
  - The portal's frontend is in the image, with no backend and no configuration, so every interface that needs one (Settings among them) is absent.
  - Nothing is in the way of a backend of ours as an element: a binary, a user unit activated on the session bus, a .portal file naming its interfaces, and one portals configuration matched by the desktop's name, which the session must then export.
  - It is on the session bus and not privileged, so the two outside readers are not required by the rule unless it talks to a system service.
  - A Settings backend serves sandboxed apps too, and what it returns is readable by every app: nothing private goes through it.
  - Where a file generated at run time may live (the person's folder, never /usr) is settled with that coordinator when this task starts.
- 2026-12-24T05:23Z What a trial of the font's name showed (gh-51514729584, arm64, apps from Flathub).
  - A sandbox gets our font files but not our font rules, so the name "Rouge System" is not found there. The portal goes on naming Inter.
  - So Thai and Korean in other makers' GTK apps fall to other fonts, while ours are used in our own apps.
  - A list of our three names cures that in GTK and Qt, but Firefox then loses Inter in its interface.
  - A way for later: one font file of ours that carries the name itself. It would change D232's form.
  - Qt apps take no font from the portal at all: KCalc draws in DejaVu Sans in its sandbox. That needs the file that Qt reads.
- 2026-12-26T23:30Z Seen by the base's side on a real machine, with a sound recorder from Flathub built on GTK 3 (through wxWidgets): its closed drop-down lists cut their text at the bottom, and everything else in the window looks right.
  - Not known whether it is ours. Its bars give the lists a height of their own, and our font or its size may need more than they give. First step: the same app with the toolkit's own font, and with ours.
- 2026-12-29T02:29Z assigned: t2395-grid-frame
- 2026-12-29T02:29Z Handed to t2395-grid-frame. The settings portal's backend is on main (desktop/portal); what is left is Qt's font and colors, the switch for our colors in libadwaita apps, the lists cut in a GTK 3 app, and pictures of real apps.
