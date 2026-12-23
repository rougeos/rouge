---
id: T678
title: Lab PC: shared with the Flatpak coordinator, in slots
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:27Z
---

## Goal

The lab PC is shared with the Flatpak coordinator, which packages apps in another repository and tests them on our desktop (owner, 2026-12-23: "Yes, I vouch for flatpak-coordinator.").

It tests three Flatpaks there, one after the other, with pictures of the screen. What it finds missing in our image comes back to us as tasks.

How it is shared:

- One of us uses the machine at a time, in a slot agreed by message, with a start and an end.
- It works over SSH as the test account: installing, running and removing its own apps.
- The KVM, the plug, updates, restarts and firmware stay with the OS coordinator, which takes the pictures.

## Done when

- [ ] The Flatpak coordinator has had its first slot, and the machine was left as it was found
- [ ] What its apps lacked in our image is listed here, each with a task or a reason

## Log

- 2026-12-23T07:27Z Coordinator: the way in is made and tried: a key that only runs commands as the test account in its session; no root, no KVM, no plug
  - Front and Select come first. DaVinci Resolve Studio needs an X server, which we do not have (T346): it waits
