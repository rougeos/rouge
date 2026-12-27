---
id: T1946
title: Computer's default name: not the same on every new computer
status: in-progress
owner: T1946's agent
area: os
created: 2026-12-27
updated: 2026-12-27T05:43Z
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
- 2026-12-27T05:41Z On an image (main run 52030909826): the initramfs sets the name before the real machine ID is there (random ID at 1.30 s, name set; ID from the TPM written at 1.68 s), and the real systemd leaves it. So DEFAULT_HOSTNAME=rouge-???? alone would give a new name at every start. Next smallest: also /etc/hostname 'rouge-????' in the image, which the real systemd reads again and fills in from the real ID
- 2026-12-27T05:43Z Built: /etc/hostname and DEFAULT_HOSTNAME 'rouge-????' in the image; E1 checks the name over a restart and against B0's machine, CA1 that a set name replaces it. Run 52064355856 (with T1947)
