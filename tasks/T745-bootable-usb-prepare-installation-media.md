---
id: T745
title: Bootable USB — Prepare installation media with a Kit app
status: queued
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T11:02Z
parent: T118
---

## Goal

The owner in T607, 2026-12-23

“We will also ship our own tool to make bootable USB, made with our UI framework.”

The goal is an easy way to try the system. This can follow launch. Coordinate the image and supported writing operation with OS. Bring platform scope and the design to the owner before implementation.

## Done when

- [ ] Agree with OS how to identify a compatible image, select a removable destination, verify the result and recover from interruption.
- [ ] Review the destructive action and the destination display with the owner. Exercise cancellation and an unavailable device using disposable media.
- [ ] Verify the installed app and a boot from the prepared media on the agreed targets.
