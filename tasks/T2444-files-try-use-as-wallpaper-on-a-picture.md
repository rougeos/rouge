---
id: T2444
title: Files — Try Use as Wallpaper on a picture
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-31T07:05Z
blocked: When you right-click a picture in Files, is Use as Wallpaper easy to find after Open, Rename and Copy? Try right-clicking Harbor plan while Coast at dusk is selected.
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
- 2026-12-31T01:53Z owner: No need for the title in context. Just use as wallpaper + common file actions that all files should have.
- 2026-12-31T02:02Z agent, iteration 2: Does this order work for the picture menu?
  - Leave Coast at dusk selected and right-click Harbor plan. The outline shows which picture you clicked. Open, Rename and Copy come first, then a divider and Use as Wallpaper. The filename heading is gone.
  - A folder or PDF keeps the three common commands. With both pictures selected, the menu offers Copy. The preview uses samples and leaves your files, clipboard and desktop unchanged.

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
- 2026-12-31T01:56Z unblocked: The owner asked for the command with the common file actions and no title.
- 2026-12-31T01:56Z started: Revise the existing focused preview and keep the desktop unchanged.
- 2026-12-31T01:56Z The owner, 2026-12-30, in the thread
  - “No need for the title in context. Just use as wallpaper + common file actions that all files should have.”
- 2026-12-31T01:57Z This preview predates the shared Files menu in T2536. Its Rename action targets the pressed item and keeps the old selection until Rename is chosen.
  - I’ll use that behavior in the preview. The sample folder supplies its own editing and navigation handlers.
- 2026-12-31T01:59Z The preview now includes the two standalone T2557 canvas updates. The task tool reports no other standalone changes to take.
  - The existing Mac module still matches this branch. The other canvas updates need changes to the framework.
- 2026-12-31T02:01Z The List preview now shows Open, Rename and Copy without a heading. A supported picture adds Use as Wallpaper after a separator.
  - Rename and folder navigation stay in the sample tree. Opening a file, copying and changing the wallpaper have no outside effect.
  - The Files and canvas source type check passed. German and Korean catalogs kept their existing translations and dropped the unused Picture label.
- 2026-12-31T02:01Z Reviewed light and dark offscreen drawings of the list and its menus. Harbor plan had an outline while Coast at dusk stayed selected.
  - Both pictures showed all four commands when targeted individually. City guide and Field notes showed Open, Rename and Copy. With both pictures selected the menu showed Copy alone.
  - These were presets in a separate copy. No windows, keyboard or pointer input, real files or desktop settings were used.
- 2026-12-31T02:02Z I reviewed the light and dark menus on the local preview branch at 27a2fd818b. The outline identifies the picture under the menu without a filename heading. A folder and a multiple selection omit the wallpaper command.
- 2026-12-31T02:02Z blocked: Waiting for review of the picture menu with common file actions and no heading in iteration 2. The installed wallpaper change and failure checks follow design approval.
- 2026-12-31T07:05Z blocked: When you right-click a picture in Files, is Use as Wallpaper easy to find after Open, Rename and Copy? Try right-clicking Harbor plan while Coast at dusk is selected.
