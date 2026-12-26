---
id: T381
title: Other toolkits' look: what the image carries (portal settings backend, fonts, icon theme, toolkit defaults)
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-26T02:46Z
---

## Goal

What the image would have to carry if the owner takes the recommendation of the desktop side's study on other toolkits' apps (kit's T378; its document is desktop/docs/proposals/other-toolkits-look.md on branch kit/t378-toolkit-look). Nothing is built before the owner decides.

Asked of the image by the study's first option:
- a Settings portal backend of ours (appearance, the GNOME interface keys, the KDE globals), its portal file and portals.conf, and the desktop's name in the session's environment;
- Inter and Fira Code in the image;
- an icon theme (only hicolor today; the licence of the candidates is the owner's call);
- a GSettings override for GTK 3 on the host, and kdeglobals with the Qt platform theme variables.

Asked by its second option, behind a switch: two read-only entries in the Flatpak permission ceiling (the account's GTK 3 and GTK 4 settings folders), and optionally a GTK 3 theme as an element.

Read on the image on 2026-12-22: the portal has no backend, GTK 3 is the only toolkit on the host, no settings storage (dconf) exists, and no toolkit variable is set.

## Done when

- [x] The owner's decision on the study is known
- [x] Each piece asked of the image is placed: an element of ours, a file in the session, or a ceiling entry, with its licence checked

## Log

- 2026-12-26T02:46Z checked: The owner's decision on the study is known
- 2026-12-26T02:46Z checked: Each piece asked of the image is placed: an element of ours, a file in the session, or a ceiling entry, with its licence checked
- 2026-12-26T02:46Z done

## Result

Every piece the study asked of the image has its place, and what an app needs of the image is on main.

- The owner's decision: settings everywhere, our colors in libadwaita apps behind a switch that starts off (D223).
- The settings portal of the desktop is in the image (T341), and so are our fonts, with their licenses.
- An icon theme is not added: the apps of other toolkits come as Flatpaks, and those bring their icons.
- Files for GTK and Qt programs on the system itself are not needed: no such program runs outside a sandbox (D413).
- The switch for our colors, and Qt's file inside a sandbox, are the desktop's next piece (T482). It asks for what it needs of the permission limit then.
