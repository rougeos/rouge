---
id: T2444
title: Files — Try Use as Wallpaper on a picture
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T20:08Z
blocked: Waiting for the owner to review the picture name and Use as Wallpaper command in iteration 1.
waiting: the owner
parent: T1528
preview: canvas kit/t2444-wallpaper: Apps/Files/Use as Wallpaper
---

## Goal

Kit proposed a way to change the desktop picture while browsing in Files. Try “Use as Wallpaper” in the context menu of one supported picture after Kit 65.

The desktop keeps its own copy (T1528). Files should pass the chosen path to Kit and let the desktop report whether the change worked. Leave the command out where the desktop has no wallpaper service.

The menu is a proposal. The wallpaper page in Settings remains part of T372.

## Thread

- 2026-12-28T20:07Z agent, iteration 1: Should Files show the picture’s full name above “Use as Wallpaper”, or show just the command?
  - The preview shows the version with the name. Leave Coast at dusk selected and right-click Harbor plan. The menu says “Harbor plan.png” to confirm which picture would become your desktop background. A shorter menu would rely on the outline around the picture you right-clicked.
  - Right-click either picture to see the command. A folder, a PDF or several selected pictures get no wallpaper command. These are sample files. Your desktop stays unchanged.

## Done when

- [ ] Review the menu with the owner on a single picture. Check which picture it names when another row is selected, and what the menu offers for a folder or several items.
- [ ] Use the desktop’s own wallpaper setting. Check a missing or damaged picture and a full disk. Explain why the change failed and leave the old wallpaper in place.
- [ ] After design review, check both Linux architectures and the installed desktop. Set a picture, move the original, then sign in again and check that the wallpaper remains.

## Log

- 2026-12-28T17:44Z blocked: Waiting for the reviewed wallpaper setting in T1528 to land on main. Try the Files menu after Kit 65.
- 2026-12-28T19:56Z started
- 2026-12-28T19:57Z unblocked
- 2026-12-28T19:57Z Kit 65 includes the wallpaper setting on main at 3d698d72c. Preparing a preview on sample pictures. The preview will leave the real desktop unchanged.
- 2026-12-28T19:59Z Kit’s table hands the menu the pressed row, or all selected rows if the press lands on one of them. The preview will use those keys and show the full picture name above the command, since the list can hide its extension.
- 2026-12-28T20:00Z Prepared Apps/Files/Use as Wallpaper in list view with Coast at dusk selected. Open the menu on Harbor plan to compare its full filename with the selected row.
  - The preview offers the command for one regular JPEG, PNG, WebP or AVIF file. It leaves the desktop unchanged and reports no success.
  - Added German and Korean drafts for the two menu labels. Source review and git diff --check are complete. The coordinator is reviewing the rendering.
- 2026-12-28T20:03Z The snapshot tool found 22 differences in native inputs between Kit 65 and the nearest local module. Waiting for the matching macOS module in 52373541008. Files type checking passed.
- 2026-12-28T20:07Z preview: canvas kit/t2444-wallpaper: Apps/Files/Use as Wallpaper
- 2026-12-28T20:07Z Rendered the list in light and dark with the matching module from main run 52373670617. In a separate copy with the menu preset to Harbor plan.png, Coast at dusk stayed selected and Harbor plan had an outline. The menu gave its full name above Use as Wallpaper.
  - Preset rows for a folder, a PDF and two pictures each produced the same pictures as the list without a menu. These were offscreen drawings with sample files. No desktop setting was changed.
- 2026-12-28T20:08Z blocked: Waiting for the owner to review the picture name and Use as Wallpaper command in iteration 1.
