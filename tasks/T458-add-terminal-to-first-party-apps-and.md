---
id: T458
title: Add Terminal to first-party apps and clarify where it can open a shell
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T09:08Z
---

## Goal

Add Terminal to the app list, distinguish the system terminal on development images from the future developer experience and keep implementation options open.

The owner, 2026-12-22

“Let’s add to the list of apps: A terminal. Probably using libghostty or something like that. Will only be in dev images for the system terminal, and will be part of the dev experience when we figure that out. Dev experience might support a multiplexer like Rex out of the box, since I believe the protocol is open.”

## Done when

- [x] Record the app, the image boundary and the timing with D152 and the OS coordinator.
- [x] Check the public references for libghostty and Rex and separate candidates from decisions.

## Log

- 2026-12-22T09:04Z started
- 2026-12-22T09:04Z D152 already names the multiplexing goal for the developer experience. The owner clarified that only development images may open a system terminal. Coordinating the wording with OS and Kit.
- 2026-12-22T09:06Z OS recorded the development-image boundary in D152 and Q150. Kit confirmed that terminal grid rendering and key handling will need design work when developer environments start.
  - The public libghostty-vt API covers emulation. Rex documents server control and program integrations. A complete published client transport specification remains unverified.
- 2026-12-22T09:06Z checked: Check the public references for libghostty and Rex and separate candidates from decisions.
- 2026-12-22T09:08Z Recorded Terminal in D502, the app list, vision and Apps plan. The decision and 15 local Markdown links passed checks. The first remote fetch timed out. Retrying from the signed commit on main.
- 2026-12-22T09:08Z checked: Record the app, the image boundary and the timing with D152 and the OS coordinator.
- 2026-12-22T09:08Z done

## Result

Terminal is on the first-party list with access to the host limited to development images. D502 and the OS update to D152 keep emulation and multiplexing choices open.

The scope and public references were reviewed. No app was built.
