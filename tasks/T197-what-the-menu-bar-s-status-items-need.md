---
id: T197
title: What the menu bar's status items need from the base system: network, Bluetooth, location, power mode, input methods, brightness
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T12:21Z
---

## Goal

From the kit coordinator's inventory of the menu bar's status items (kit/design/status-items.md section 7, task T193; nothing decided, the owner has a question open on how the items work). It lists what each panel would need from the base system, with four findings read from os/elements/rouge/system.bst and freedesktop-sdk's element list and not checked on a running image: the image runs systemd-networkd and wpa_supplicant while spec 04 designs on NetworkManager; BlueZ and geoclue exist in freedesktop-sdk but are not in our image; there is no power-mode service and no input-method daemon in either; nothing in freedesktop-sdk sets an external display's brightness.

## Done when

- [ ] Each of the four findings confirmed or corrected on a running image, and spec 04 brought in line with what the image runs or the image with the spec
- [ ] For each status panel, what the base system must provide, what exists upstream, and what would be an element of ours, with its size
- [ ] The choices that are the owner's (which network stack, which of these services ship first) put to the owner
