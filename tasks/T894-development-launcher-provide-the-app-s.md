---
id: T894
title: Development launcher — Provide the app’s own data folder
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T15:41Z
parent: T891
---

## Goal

Files T891 needs a separate window database for development. On an image, OS T756 will provision the installed app. A trial Flatpak already has its own folder. A checkout started by kit-react dev is a separate case.

Start Files under a development ID with a generated Home and a shared data directory in its parent environment. Kit correctly ignores that shared directory. The development launcher needs to provide a usable private data folder before the app starts. Preserve the distinction between durable data and a cache that may be unavailable.

## Done when

- [ ] A development launch can use appFolders().data for its development ID, even if the parent environment had only the shared account folder. The installed database stays untouched.
- [ ] Document which development entry points provide the folders and how a clean generated Home works. Hand the launch example back to Apps in T891.
