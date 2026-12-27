---
id: T1946
title: Computer's default name: not the same on every new computer
status: in-progress
owner: T1946's agent
area: os
created: 2026-12-27
updated: 2026-12-27T05:29Z
parent: T863
---

## Goal

Two new computers on one network do not have the same name.

The setup no longer asks for a name (owner, relayed by the apps coordinator on 2026-12-27, T497): a computer starts with a default one, and Settings changes it later.

Today every computer without a name of its own is called "rouge", from the image. On one network two of them cannot be told apart, and a router's list shows the same name twice.

## Done when

- [ ] A computer that was never named has a name of its own, the same one after every restart
- [ ] It holds nothing that identifies the person or the device: no serial number, no account name
- [ ] A name given in Settings wins, and an image test shows both

## Log

- 2026-12-27T05:28Z assigned: T1946's agent
- 2026-12-27T05:29Z started
- 2026-12-27T05:29Z Started: reading systemd 261.5 and our initramfs; checking on a running main image (own mac-vm)
