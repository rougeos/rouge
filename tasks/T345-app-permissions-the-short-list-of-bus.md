---
id: T345
title: App permissions: the short list of bus names and the settings portal's contents, for review
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-27T17:26Z
---

## Goal

The owner reviews the full short list of session bus names that apps may reach, and the coordinator reviews exactly what the settings portal hands an app (D196, Q179).

The owner, 2026-12-21, answering T277:

"P1: Yes, short list that we accept. Have me review that full list at some point."

"P4: Yes, let's provide apps with the info they need. I'll let you review exactly what's in it, and if anything needs further review."

The product's permission list is written only after this review.

## Done when

- [ ] The full list of bus names, each with what it is for, who serves it on Rouge and how many of Flathub's apps name it, from the audit
- [x] Every namespace and key the settings portal returns on our image, measured in a VM, with what each tells about the person or the machine
- [ ] Both put to the owner on the board in a form to rule on, with the trash, and the rulings recorded
- [ ] The product image's list written from the rulings

## Log

- 2026-12-26T02:46Z The settings portal, read on the image: 14 values in three groups. The coordinator's review: all may be given, nothing needs the owner's ruling.
  - Appearance: light or dark, the accent color, more contrast, less motion.
  - What GTK reads: the fonts and their sizes, how text is drawn, the text size, animations, the names of the icon and pointer themes.
  - The side and order of the window buttons.
  - None of it names the person, the computer or anything installed. Together the choices could help to recognize a person again, as in every browser; they are few and mostly at their first setting.
  - A value added later is read for the same question before it lands.
- 2026-12-26T02:46Z checked: Every namespace and key the settings portal returns on our image, measured in a VM, with what each tells about the person or the machine
- 2026-12-26T02:46Z The names on the session bus that apps may reach today, with how many of Flathub's 4,224 apps ask for each (metadata of 2026-12-20):
  - com.canonical.AppMenu.Registrar, 1,061 apps: an app gives its menus to the menu bar.
  - org.kde.StatusNotifierWatcher, 489: an app puts an icon in the menu bar.
  - org.freedesktop.ScreenSaver, 114: a video keeps the screen on.
  - org.freedesktop.FileManager1, 93: "show in folder".
  - None of the four has a program of ours behind it yet; each comes with the desktop's piece for it.
  - Asked for more often and refused: two old names of KDE's settings (about 930 each; the portal gives the same), org.freedesktop.Notifications (392), org.freedesktop.secrets (229; an app gets a secret of its own instead, T1536), org.freedesktop.Flatpak (189; it would run programs outside the sandbox).
  - To try before the owner reads the list: whether apps that ask for org.freedesktop.Notifications still show a notification through the portal.
  - It goes to the owner after T1138, which asks about names of the same kind.
- 2026-12-27T00:28Z One of the open points changes its weight: with the front end at 1.22.2 (T1835) an app in a sandbox can get sound's priority for its audio thread through the desktop portal, which the version before always refused. The test images give it; a product image gives it only once the owner has ruled on the open list.
- 2026-12-27T17:26Z started
