---
id: T2534
title: Qt and KDE's apps: our font and colors, from a file of ours
status: in-progress
owner: t2534-kde-names
area: kit
created: 2026-12-29
updated: 2026-12-29T07:40Z
parent: T482
---

## Goal

Qt and KDE's apps in a sandbox take our font, colors, accent and light or dark, as GTK's apps do (T482).

The trial of 2026-12-29 (gh-52448820468) found a way that needs no new permission and no patch: a small file of ours stands in for the person's own `kdeglobals`, in a folder that every sandbox already sees, and our portal answers KDE's names.

The base system's half is three lines in the global override for sandboxed apps; it is a task of area `os`.

Known limit: Dolphin turns only in part until it is opened again. The cause is not known.

## Done when

- [ ] The desktop writes a kdeglobals of its own, with our font and colors, and again at each change of the look
- [ ] Our portal answers KDE's names for the font and the colors
- [ ] KCalc and qBittorrent turn from light to dark while they run, in an image

## Log

- 2026-12-29T04:38Z assigned: t2534-kde
- 2026-12-29T04:39Z started
- 2026-12-29T04:44Z Built: rouge-gtk-style writes icons/rouge-look/kdeglobals, portal answers org.kde.kdeglobals.* from the same values, toolkit.rs no longer calls widgets apps unknown under KDE's theme. Job with the four apps next.
- 2026-12-29T05:34Z Done on kit/t2534-kde at f1f4695bb0, not landed.
  - Four apps with the real writer and portal: 82 checks, 0 red (gh-52454194401). KClock was one change behind (the file read before it was written) until the portal told KDE's values again when the file is replaced.
  - Portal units, clippy and the style unit after the last small fix: passed (gh-52456883607).
  - Not tried in an image or with our Flatpak.
- 2026-12-29T05:38Z The desktop's half is built (kit/t2534-kde f1f4695bb0): KDE's and Qt's apps take our font and colors, checked with four such apps, 82 checks, none red.
  - Both outside readings of it have started. The base's half (a few lines of the Flatpak settings) follows when ours is on main.
- 2026-12-29T05:43Z Both outside readings received, judged. One repair round: the colors come from the framework's own accent rule, so that words stay readable with every accent.
- 2026-12-29T06:08Z Repair round done on kit/t2534-kde: both outside readings received, judged.
  - Four apps with the real writer and portal: 83 checks, 0 red (gh-52459145556). Portal unit tests and clippy pass after a test-only fix, and the accent faults are red (gh-52461444373).
  - The unit now writes three folders only; it needs the base system's tmpfiles lines in the same change as the pin.
- 2026-12-29T06:12Z Read again and joined into kit/joint-70. The selection, the links and the ordinary words can be read over a grid of accents.
  - The base system's lines come with the image that has it: three in the Flatpak settings, four that make the folders for a new account.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T06:53Z Three variables, with and without (x86_64, real Flatpaks, run gh-52466143742, 36 starts).
  - Worse with them: KCalc in dark with our kdeglobals missing (folder there or not) is unreadable (white display, grey buttons and menu with barely visible words); without the variables it is correctly dark. Light is fine.
  - No difference seen: KClock, Telegram, calibre, Viber, gedit. Zoom and Obsidian opened no window either way, so no Electron result.
- 2026-12-29T06:53Z Measured what an app of KDE's sees when our file is missing: its calculator is unreadable in dark. With the file it is right, and apps with a Qt of their own start as before.
  - So the three settings for apps are held back from the base's next image. A second file in the image, for when the person's is missing, is being measured.
- 2026-12-29T07:26Z Fallback kdeglobals in the image: none of the three tried makes a missing file readable in dark (KCalc buttons 2.2:1 with our light file whole, menu 1.2:1 without it). The portal's KDE answers give dark grounds while the words come from the file or KDE's light default.
  - An experiment with a portal that never answers KDE names: missing file readable in light and dark with no fallback (runs gh-52468379892, gh-52470873841).
  - Repair on kit/t2534-fallback d2f3031579: GTK's off no longer removes Qt's file (unit tests 13 passed, clippy, style.py all passed).
- 2026-12-29T07:40Z No fixed file in the image can stand in for a missing one: it cannot follow light and dark, so an app's words and its background came from different looks.
  - What does work, tried on hosted machines: when the desktop does not answer KDE's own names, a missing file is readable in light and in dark.
  - Next: the desktop answers those names only while the account has our file of colors. Turning the text size for GTK apps off no longer removes that file; this is joined into the 70th build.
- 2026-12-29T07:40Z assigned: t2534-kde-names
