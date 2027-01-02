---
id: D451
title: The full list of what an app in a sandbox may reach on the session bus is approved
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D190, D196]
specs:
  - specs/03-app-model.md
---

# D451: What an app in a sandbox may reach on the session bus

Programs of a person's session talk to each other by name over a common line, the session bus. An app in a sandbox reaches three names there: the app menu, the status icons and the file manager. Everything else goes through the portals, the system's own counter, which can ask the person first. All other names are refused.

**Status:** decided on 2026-12-27 by the owner, answering task T345 (the first of three options, as recommended). The test image has had a list since 2026-12-21; two lines of it go with this decision. A product image has none yet.

## Context

[D196](D196-app-permissions-second-rulings.md) decided on a short list that we serve ourselves, and the owner wanted to see it in full once: "Yes, short list that we accept. Have me review that full list at some point." Until then the lines were marked open.

Every name was counted in the packages of the 4,224 apps on Flathub.

## The list

| Name | What a person gets | Apps that ask |
| --- | --- | --- |
| `com.canonical.AppMenu.Registrar` | The app's own menus in the top bar | 1,061 |
| `org.kde.StatusNotifierWatcher` | The app's icon in the top bar | 489 |
| `org.freedesktop.FileManager1` | "Show in folder" | 94 |

- **What an app may be called** stays as it was: its own id, its name as a media player ([D408](D408-player-names-an-app-declares.md)), and second names by the rule of [D414](D414-a-second-name-for-an-app.md).
- **The portals stay open,** and the camera, the screen, the location and USB devices only after the person's yes. A portal that is new in a later version is closed until it is added.
- **The trash:** an app may move a file there that it could already change or delete. The person gets it back in Files. This confirms the reading in D196.

**Added on 2027-01-02, for [D578](D578-settings-of-our-apps-inside-settings.md):** one name of our own, `com.rougeos.AppSettings`. It opens the calling app's own page in Settings. The desktop takes the app from the connection, never from its words, so an app opens no other app's page. The coordinator added it; the owner's list above is unchanged.

What goes from the test image's list:

- **The old name for "keep the screen on"** (`org.freedesktop.ScreenSaver`, 114 apps). The portal does the same, and works today.
- **The portal for a game mode.** Ours starts by itself, when a game does.

What stays refused, with what works instead:

- The other programs' passwords (231 apps): each app has a safe of its own.
- Running programs outside the sandbox (189 apps): nothing ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)).
- The old way to show notifications (392 apps): most apps use the portal by themselves.

## Options considered

1. **The list as above.**
2. **The same, with the old name for "keep the screen on".** One video app is known that has no other way (Haruna).
3. Point by point.

## Why

Each name that stays has no portal that does the same. Each that goes has one, or is not needed. The owner took the recommendation and gave no further reason.

## What it costs

- Haruna does not keep the screen on while it plays, until it uses the portal.
- A few older apps show no notifications.
- Nothing answers the three names on our system yet, nor the trash for these apps. Until then an app finds nobody there and loses that one feature.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5; the list's form is in [os/docs/flatpak-ceiling.md](../os/docs/flatpak-ceiling.md).
- Tasks T345 (the question and the list in the image), T2300 (menus), T2301 (status icons), T2302 ("show in folder") and T783 (the trash).
