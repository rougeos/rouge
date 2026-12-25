---
id: T1488
title: The Mac's disk: three old Linux machines and what Docker no longer uses
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T06:01Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] The owner has said what may go
- [ ] It is gone, and the free space before and after is in the log

## Log

- 2026-12-24T18:33Z asked: May I delete three old Linux machines and clear what Docker no longer uses? Together that is up to about 190 GB. The three machines are rouge-de-gpui, rouge-de-dioxus and rouge-de-web, 67 GB together. They are from the first weeks, when we compared ways to build the desktop. Nothing of today's work runs in them. Deleting them cannot be undone. Docker holds 56 GB of images that no container uses and 65 GB of build leftovers. Whatever is needed again is downloaded or built again, which costs time once. Docker is shared with your other projects on this Mac, so their unused images would go too. I would leave Docker's nine data volumes alone. The disk has 226 GB free. It lost about 230 GB in the last two days, so at that pace it is full on December 26. (1: Yes to both; 2: Only the three machines; 3: Only Docker's unused images and leftovers; 4: Neither for now)
- 2026-12-25T06:01Z Where the disk goes, as far as it is found today.
  - A storage trial of the OS part held 81 GB at its largest and took the free space from 199 to 175 GB within minutes. Its agent now keeps one test disk at a time, deletes each at once and stops at 130 GB free.
  - What is deleted inside the Linux machines comes back to the Mac.
  - For the question here: the image that OS builds with (bst2, 2.6 GB) stays in any case. The rest of the images and the build cache is not from the OS part.
