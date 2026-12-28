---
id: T1667
title: Store — Choose the name for finding and managing apps
status: done
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-27T04:08Z
parent: T508
---

## Goal

Choose a name for the application where people find, install, update and remove software.

The owner on 26 December in T508

“Let's not call this App Store. Let's do an inventory of names used on different systems so that I can pick.”

GNOME calls it [Software](https://apps.gnome.org/Software/). KDE Plasma uses [Discover](https://apps.kde.org/discover/). Ubuntu uses [App Center](https://documentation.ubuntu.com/release-notes/24.04/) and elementary OS uses [AppCenter](https://appcenter.elementary.io/).

The branded names include [Microsoft Store](https://support.microsoft.com/en-us/accounts-billing/get-trusted-apps-and-games-from-microsoft-store), [COSMIC Store](https://support.system76.com/articles/pop-basics/) on Pop!_OS and [Google Play Store](https://support.google.com/googleplay/answer/190860?hl=en) on Android. Apple uses [App Store](https://www.apple.com/app-store/).

## Choice

Which name should appear under the icon and in the window?

GNOME uses Software, Ubuntu and elementary OS use App Center or AppCenter, and KDE uses Discover. Windows, Pop!_OS and Android put their brand before Store.

I lean toward Software. It covers finding, installing and updating apps, and leaves Discover free for the featured page. You can also suggest a different name.

1. Software
2. App Center
3. Store
4. Rouge Store
5. Discover

Lean: 1

## Answer

- 2026-12-27T04:01Z option 1: Software

## Done when

- [x] Record the chosen name in the app list, the design and the plan. Keep the package identifier stable unless a separate change requires it.

## Log

- 2026-12-26T13:26Z started
- 2026-12-26T13:26Z Checked eight names against the publishers’ own product pages and support material. Store is the working title in the next T508 sample.
- 2026-12-26T13:26Z asked: Which name should appear under the icon and in the window? GNOME uses Software, Ubuntu and elementary OS use App Center or AppCenter, and KDE uses Discover. Windows, Pop!_OS and Android put their brand before Store. I lean toward Software. It covers finding, installing and updating apps, and leaves Discover free for the featured page. You can also suggest a different name. (1: Software; 2: App Center; 3: Store; 4: Rouge Store; 5: Discover)
- 2026-12-27T04:01Z answered: option 1 (Software)
- 2026-12-27T04:02Z Owner, 2026-12-27 UTC
  - “Software”
  - Use this in the app list and the window. Keep the package identifier and source folder stable.
- 2026-12-27T04:05Z Updated the seven preview links in T508 for the Software group. Verified the signed local change 6ae1079a7 touches only the group name and the visible and accessible text. D552 closes Q537.
- 2026-12-27T04:07Z checked: Record the chosen name in the app list, the design and the plan. Keep the package identifier stable unless a separate change requires it.
- 2026-12-27T04:08Z done

## Result

Software is the name under the icon and in the window. D552, the app list and plan landed in e24860602. The T508 design uses the name in 6ae1079a7. The package identifier remains unchanged.
