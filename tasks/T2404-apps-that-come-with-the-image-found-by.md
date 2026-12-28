---
id: T2404
title: Apps that come with the image: found by the launcher, the dock and the desktop
status: done
owner: t545-header-nav
area: kit
created: 2026-12-28
updated: 2026-12-28T16:00Z
parent: T515
---

## Goal

Software, and later the other apps we ship, will be Flatpaks that are part of the image, in an installation of their own beside the computer's and the person's (T515, T2397).

The desktop does not look there yet. `kit/crates/core/src/app_folders.rs` reads the account's installation, `/var/lib/flatpak` and `/usr/share`, and the compositor's `installations()` in `desktop/compositor/src/translate.rs` has a list of its own.

Both need the image's installation as one more folder, after the person's and the computer's. The base system writes the exact path here as soon as it is settled.

Without it Software is in the image and nobody can open it.

## Done when

- [x] An app that is only in the image's installation is in the launcher and can be put in the dock
- [x] Its window has its name and icon

## Log

- 2026-12-28T14:42Z The path is settled: /usr/share/rouge/flatpak/core. It is already compiled into our Flatpak and the apps service, so it does not move.
  - In app_folders.rs: the data folder /usr/share/rouge/flatpak/core/exports/share, after /var/lib/flatpak, the order Flatpak itself has.
  - In the compositor's installations(): /usr/share/rouge/flatpak/core as the last entry.
  - Neither may come from a variable. A missing folder is normal: an image without such apps has none.
- 2026-12-28T14:42Z assigned: t545-header-nav
- 2026-12-28T14:42Z started
- 2026-12-28T14:46Z Built on kit/t2404-image-apps at 2d1c9d642; a hosted job (gh-52318595388) is running the unit tests, the apps check and six faults.
  - The image's installation counts before the person's and the computer's, not after them as first written: Flatpak starts an id of ours from the image alone, and the step that would remove another copy is not built, so after them a stale copy would be shown while the image's one starts. It is also how T2164 has it (the image's first).
- 2026-12-28T15:02Z Ready to land: kit/t2404-image-apps at 04645f25d.
  - Hosted job gh-52319520203 (arm64): the helper's, compositor's and portal's unit tests and the apps check (names) pass; six faults each turned their test red.
  - Which entry is shown and which starts, for an id of ours in both places: the image's, both. Flatpak starts it from the image alone.
  - Not tried: on an image with a real installation; no click on the launcher or the dock. The portal cannot ask Flatpak about an image app (flatpak info does not look there), so it treats its right to save as unknown.
- 2026-12-28T15:02Z checked: An app that is only in the image's installation is in the launcher and can be put in the dock
- 2026-12-28T15:02Z checked: Its window has its name and icon
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z done

## Result

On main with the 63rd build. An app that comes with the image as a Flatpak is in the launcher, can be kept in the dock, and its window has its name and icon.
