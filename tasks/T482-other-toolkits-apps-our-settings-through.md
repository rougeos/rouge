---
id: T482
title: Other toolkits' apps: our settings through the portal, and our colors in libadwaita apps behind a switch
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:17Z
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
