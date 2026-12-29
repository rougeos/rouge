---
id: T482
title: Other toolkits' apps: our settings through the portal, and our colors in libadwaita apps behind a switch
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-22
updated: 2026-12-29T03:19Z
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
- 2026-12-29T02:31Z started
- 2026-12-29T02:36Z Begun: what is there today is looked at first, with real apps (hosted job gh-52434357857, arm64, kit/t482-trial, which never lands)
  - Ten apps from Flathub on libadwaita, GTK 4, GTK 3 and Qt 6, under our compositor, with our portal and the two style files as on the image.
  - Each is started in light, turned to dark while it runs, and started again in dark with another accent: pictures, the fonts it has open, its colors, who draws its frame.
  - A GTK app's time to its first window, with nobody behind the settings portal and with ours.
  - Read in KDE's and Qt's public sources: the platform theme in KDE's runtime takes font and colors through the settings portal (org.kde.kdeglobals.*), so Qt may need no file and no permission, only two variables in the session. The same job tries it, with a stand-in for our portal.
  - The cut lists of GTK 3 (the entry of 2026-12-26) were repaired in T1844, on main.
- 2026-12-29T03:04Z The colors for libadwaita's apps were seen in real apps from the store (gh-52435239313, arm64), under our compositor with our portal.
  - A small libadwaita app and GNOME's Calculator show our white, chrome and yellow; they turn dark while they run, give way to high contrast, and come back.
  - An app that is always dark gets our dark ones. An app with an accent of its own keeps it.
  - Unchanged, as expected: a plain GTK 4 app (pavucontrol), a GTK 3 one (gedit) and an app on GNOME's runtime 48.
  - The text editor's page keeps the colors of its own scheme, between bars in ours.
  - Found while looking: our file would have put our yellow over an accent that a person chose (T1530). The lines of the accent are now left out then, and libadwaita shows its nearest (54431eb96e). Its check runs in gh-52438022231.
  - Not judged there: the unit that writes the file again on a change (test/style.py), since the job had no service manager of a user. The same job now has one.
- 2026-12-29T03:19Z Our colors for libadwaita's apps are handed in (kit/t482-toolkits, b2e7d3d824), off at first.
  - The unit that writes the file again on a change is green in a real user manager, 9 lines, and its two faults are red (gh-52438022231). Portal and helper unit tests and clippy are green there too.
  - A person's own accent is libadwaita's to show: seen with blue, in light and in dark.
  - The row for Settings is a canvas entry, looked at in light and dark (gh-52437947262). It is not asked of the owner yet.
  - Not judged: npm test as a whole (my job ran it before the native module was built), x86_64, and the units in an image.
  - Asked of the base's coordinator: whether a service may have a user unit of kind .path, which its check does not allow today. Without it the colors change at the next sign-in.
  - The survey's first run (gh-52434357857) broke on its own script, except for the start times: a GTK app opens in 0.25 to 0.5 s with our settings portal and as fast with none, three starts each, twice. The rest runs again in gh-52439514331.
