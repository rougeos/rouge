---
id: T345
title: App permissions: the short list of bus names and the settings portal's contents, for review
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-28T13:56Z
---

## Goal

The owner reviews the full short list of session bus names that apps may reach, and the coordinator reviews exactly what the settings portal hands an app (D196, Q179).

The owner, 2026-12-21, answering T277:

"P1: Yes, short list that we accept. Have me review that full list at some point."

"P4: Yes, let's provide apps with the info they need. I'll let you review exactly what's in it, and if anything needs further review."

The product's permission list is written only after this review.

## Choice

Apps in a sandbox: is this the right list of what they may reach? You asked to review it once in full.

Programs of yours talk to each other by name over a common line, the session bus. Example: a music app says "I am a player", and your media keys find it. An app in a sandbox reaches only the names on our list; everything else is refused.

What an app may talk to, with how many of Flathub's 4,224 apps ask for it:
- The app menu (1,061): the app's own menus in the top bar.
- The tray (489): the app's icon in the top bar.
- The file manager (94): "show in folder".
- The screen saver, by its old name (114): a video keeps the screen on. I would drop it: the portal does the same, and it works today.

What an app may be called stays as you ruled: its own name, its player name, and the second names on our list.

The portal is the system's own counter, which can ask you first. All of it stays open, and camera, screen, location and USB devices only after your yes. One part goes: "game mode", since ours starts by itself.

The trash: an app may move a file there that it could already change or delete. You get it back in Files.

What stays refused, with what works instead:
- Other programs' passwords (231): each app has a safe of its own.
- Running programs outside the sandbox (189): nothing.
- The old way to show notifications (392): most apps use the portal by themselves; a few older ones will show nothing.

Not finished on our side, whatever you answer: nothing answers the app menu, the tray, "show in folder", the trash or notifications for these apps yet.

I recommend the first option. The second keeps the old screen saver name because one video app we know of, Haruna, has no other way.

1. Yes, the list as above
2. Yes, but keep the old screen saver name too
3. I answer point by point

Lean: 1

## Answer

- 2026-12-28T05:55Z option 1: Yes, the list as above

## Done when

- [x] The full list of bus names, each with what it is for, who serves it on Rouge and how many of Flathub's apps name it, from the audit
- [x] Every namespace and key the settings portal returns on our image, measured in a VM, with what each tells about the person or the machine
- [x] Both put to the owner on the board in a form to rule on, with the trash, and the rulings recorded
- [x] The product image's list written from the rulings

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
- 2026-12-27T17:33Z Read the ceiling, the decisions and the audit's Flathub metadata (4,224 apps): counts per bus name are taken.
- 2026-12-27T17:33Z Read how libnotify, GLib, KNotification, Qt's tray, Chromium, Electron and libsecret behave in a sandbox; checking which portals the image exports.
- 2026-12-27T17:35Z Drafted the full list with a verdict for each line, and the question for the owner, for the coordinator to ask. By reading the source only, no trial. No repository file changed.
- 2026-12-27T17:35Z Found while reading:
  - No sandboxed app's notification arrives today: the old name is refused and the desktop's half of the portal is not offered yet (T1832).
  - The trash portal is allowed but refuses our folders (T724).
  - Nothing answers the app menu, tray and show-in-folder names yet, and no task builds them.
- 2026-12-27T17:37Z asked: Apps in a sandbox: is this the right list of what they may reach? You asked to review it once in full. Programs of yours talk to each other by name over a common line, the session bus. Example: a music app says "I am a player", and your media keys find it. An app in a sandbox reaches only the names on our list; everything else is refused. What an app may talk to, with how many of Flathub's 4,224 apps ask for it: - The app menu (1,061): the app's own menus in the top bar. - The tray (489): the app's icon in the top bar. - The file manager (94): "show in folder". - The screen saver, by its old name (114): a video keeps the screen on. I would drop it: the portal does the same, and it works today. What an app may be called stays as you ruled: its own name, its player name, and the second names on our list. The portal is the system's own counter, which can ask you first. All of it stays open, and camera, screen, location and USB devices only after your yes. One part goes: "game mode", since ours starts by itself. The trash: an app may move a file there that it could already change or delete. You get it back in Files. What stays refused, with what works instead: - Other programs' passwords (231): each app has a safe of its own. - Running programs outside the sandbox (189): nothing. - The old way to show notifications (392): most apps use the portal by themselves; a few older ones will show nothing. Not finished on our side, whatever you answer: nothing answers the app menu, the tray, "show in folder", the trash or notifications for these apps yet. I recommend the first option. The second keeps the old screen saver name because one video app we know of, Haruna, has no other way. (1: Yes, the list as above; 2: Yes, but keep the old screen saver name too; 3: I answer point by point)
- 2026-12-27T18:17Z checked: The full list of bus names, each with what it is for, who serves it on Rouge and how many of Flathub's apps name it, from the audit
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:55Z answered: option 1 (Yes, the list as above)
- 2026-12-28T05:56Z checked: Both put to the owner on the board in a form to rule on, with the trash, and the rulings recorded
- 2026-12-28T05:56Z Approved as it stands: D451. Now the two lines leave the test image's list, the open marks go, and the product's list is written.
- 2026-12-28T05:57Z The coordinator's last item started: the test list's two lines, the product list in source, docs and test, on base/bus-names.
- 2026-12-28T05:57Z priority: cleared
- 2026-12-28T06:02Z Pushed to base/bus-names with [image] [integrity:play]:
  - the test list without the old screen saver name and the game mode portal, no #open block left;
  - the product's list in os/files/flatpak-ceiling/ceiling, linted by check-sources, installed by nothing;
  - G18 also checks the old name is not the app's, with a granted start as its control.
  - Local checks pass (check-sources 35 ok, 3 need Linux; lint; service-check self-test; the test's scripts tried against a real bus proxy). Waiting for the run.
- 2026-12-28T06:40Z Run 52236176878: sources lint green; both image jobs still building after 38 minutes; the play group follows.
- 2026-12-28T07:24Z Run 52236176878 green, group play whole (20 rows PASS, G18 with its control: without the grant the old name is not found, with it it is).
  - Added after it, [skip ci]: the lint holds the product's list to the test list, run by check-sources (36 passed, 3 need Linux).
- 2026-12-28T07:28Z Read whole and merged into the seventeenth's branch. Group play is green on an image (run 52236176878): an app is told that nobody has the old name for keeping the screen on, and the portal works. A check now holds the product's list to the test list.
- 2026-12-28T07:28Z blocked: Built and in the seventeenth joint branch. Waits for that branch's run on an image, then it lands.
- 2026-12-28T13:56Z checked: The product image's list written from the rulings
- 2026-12-28T13:56Z done

## Result

On main with the seventeenth joint branch. The approved list of what a sandboxed app may reach is in the test image, and the product's list is written from the same rulings and held to it by a check.
