---
id: T2848
title: Dock — Return the keyboard promptly when Open Folder fails
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T02:19Z
parent: T2760
---

## Goal

When the dock cannot open a folder, return the keyboard to the window the person was using as soon as the refusal is known. Respect a later choice of window.
On x86_64 TEST image 33, open Home in Files. With Downloads unreadable, click Downloads in the dock. Its card reports “This folder cannot be read”. Press Open Folder.
The card closed within 0.25 seconds. The dock had reported fileUnreadable by 1.57 seconds, but the only window was still inactive and unfocused at 4.62 seconds. Home had focus again at 6.55 seconds, before access was restored. Run 52884300267, steps 11 to 12b.

## Done when

- [ ] After a dock folder request fails, the previous window can receive keyboard input promptly without another click. A later choice of window keeps the keyboard.
- [ ] Check the refusal and an ordinary successful open. Tell Apps which desktop build to check.
