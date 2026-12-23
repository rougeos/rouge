---
id: T694
title: The apps menu shows an entry that starts nothing
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T08:38Z
---

## Goal

Every entry in the apps menu starts something.

The image carries cups.desktop, 'Manage Printing', from freedesktop-sdk. It runs htmlview, a program that is not in the image, so a click does nothing. Printing itself is not affected.

## Done when

- [ ] cups.desktop is not in any image
- [ ] The lint job refuses an image with a visible app entry whose program is not in it
