---
id: T783
title: Files — Keep the Home Trash private from sandboxed apps
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:05Z
parent: T723
---

## Goal

The owner chose private Trash in T723. Follow up the T724 Home volume trial after T756. Files will move items in Home directly, outside Flatpak.

Keep payloads and their original locations inaccessible through an app’s general Home grant. A write to the covering directory must fail visibly.

## Done when

- [ ] Support same-volume moves and ensure the per-account Trash exists before apps start on a new account and on sign-in.
- [ ] Check the Home grant and read-only cover with the image. Confirm Files can put an item back. Keep portal policy in Q179 separate.
