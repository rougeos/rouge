---
id: T1488
title: The Mac's disk: three old Linux machines and what Docker no longer uses
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-26T11:53Z
parent: T626
---

## Goal

The owner's Mac had 458 GB free in the night of December 22 and has 226 GB now. When it is full, every build and test machine on it stops.

What this area may clear by itself is cleared: ten compile folders today, and from now on each build on the Mac removes those that nobody used for two days. It gave back 7 GB, because these folders share most of their content.

What would free much more is not ours to delete without a word.

## Choice

May I delete three old Linux machines and clear what Docker no longer uses? Together that is up to about 190 GB.

The three machines are rouge-de-gpui, rouge-de-dioxus and rouge-de-web, 67 GB together. They are from the first weeks, when we compared ways to build the desktop. Nothing of today's work runs in them. Deleting them cannot be undone.

Docker holds 56 GB of images that no container uses and 65 GB of build leftovers. Whatever is needed again is downloaded or built again, which costs time once. Docker is shared with your other projects on this Mac, so their unused images would go too. I would leave Docker's nine data volumes alone.

The disk has 226 GB free. It lost about 230 GB in the last two days, so at that pace it is full on December 26.

1. Yes to both
2. Only the three machines
3. Only Docker's unused images and leftovers
4. Neither for now

Lean: 1

## Answer

- 2026-12-26T11:26Z option 1: Yes to both

## Done when

- [x] The owner has said what may go
- [x] It is gone, and the free space before and after is in the log

## Log

- 2026-12-24T18:33Z asked: May I delete three old Linux machines and clear what Docker no longer uses? Together that is up to about 190 GB. The three machines are rouge-de-gpui, rouge-de-dioxus and rouge-de-web, 67 GB together. They are from the first weeks, when we compared ways to build the desktop. Nothing of today's work runs in them. Deleting them cannot be undone. Docker holds 56 GB of images that no container uses and 65 GB of build leftovers. Whatever is needed again is downloaded or built again, which costs time once. Docker is shared with your other projects on this Mac, so their unused images would go too. I would leave Docker's nine data volumes alone. The disk has 226 GB free. It lost about 230 GB in the last two days, so at that pace it is full on December 26. (1: Yes to both; 2: Only the three machines; 3: Only Docker's unused images and leftovers; 4: Neither for now)
- 2026-12-25T06:01Z Where the disk goes, as far as it is found today.
  - A storage trial of the OS part held 81 GB at its largest and took the free space from 199 to 175 GB within minutes. Its agent now keeps one test disk at a time, deletes each at once and stops at 130 GB free.
  - What is deleted inside the Linux machines comes back to the Mac.
  - For the question here: the image that OS builds with (bst2, 2.6 GB) stays in any case. The rest of the images and the build cache is not from the OS part.
- 2026-12-26T11:26Z answered: option 1 (Yes to both)
- 2026-12-26T11:53Z checked: The owner has said what may go
- 2026-12-26T11:53Z checked: It is gone, and the free space before and after is in the log
- 2026-12-26T11:53Z Done on the owner's yes (option 1).
  - The three old Linux machines are deleted. They held caches, old build folders and trials of the first weeks; nothing in them was at work and no repository lay there. Free space: 149 GB before, 208 GB after.
  - Docker's unused images and its build cache are cleared, the Mac part's old ones with that coordinator's word. Free space after: 297 GB.
  - Kept: the nine data volumes, the two images that builds use (bst2 and fedora:44), and the image of one stopped container.
- 2026-12-26T11:53Z done

## Result

The three old Linux machines and what Docker no longer used are gone, on the owner's yes. The Mac has 297 GB free, where it had 149 GB. The data volumes and the two images that builds use were kept.
