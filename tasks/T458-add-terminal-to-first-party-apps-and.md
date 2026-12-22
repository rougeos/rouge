---
id: T458
title: Add Terminal to first-party apps and clarify where it can open a shell
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T09:04Z
---

## Goal

Add Terminal to the app list, distinguish the system terminal on development images from the future developer experience and keep implementation options open.

The owner, 2026-12-22

“Let’s add to the list of apps: A terminal. Probably using libghostty or something like that. Will only be in dev images for the system terminal, and will be part of the dev experience when we figure that out. Dev experience might support a multiplexer like Rex out of the box, since I believe the protocol is open.”

## Done when

- [ ] Record the app, the image boundary and the timing with D152 and the OS coordinator.
- [ ] Check the public references for libghostty and Rex and separate candidates from decisions.

## Log

- 2026-12-22T09:04Z started
- 2026-12-22T09:04Z D152 already names the multiplexing goal for the developer experience. The owner clarified that only development images may open a system terminal. Coordinating the wording with OS and Kit.
