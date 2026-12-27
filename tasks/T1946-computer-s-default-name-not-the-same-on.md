---
id: T1946
title: Computer's default name: not the same on every new computer
status: done
owner: T1946's agent
area: os
created: 2026-12-27
updated: 2026-12-27T08:56Z
parent: T863
---

## Goal

Two new computers on one network do not have the same name.

The setup no longer asks for a name (owner, relayed by the apps coordinator on 2026-12-27, T497): a computer starts with a default one, and Settings changes it later.

Today every computer without a name of its own is called "rouge", from the image. On one network two of them cannot be told apart, and a router's list shows the same name twice.

## Done when

- [x] A computer that was never named has a name of its own, the same one after every restart
- [x] It holds nothing that identifies the person or the device: no serial number, no account name
- [x] A name given in Settings wins, and an image test shows both

## Log

- 2026-12-27T05:28Z assigned: T1946's agent
- 2026-12-27T05:29Z started
- 2026-12-27T05:29Z Started: reading systemd 261.5 and our initramfs; checking on a running main image (own mac-vm)
- 2026-12-27T05:41Z On an image (main run 52030909826): the initramfs sets the name before the real machine ID is there (random ID at 1.30 s, name set; ID from the TPM written at 1.68 s), and the real systemd leaves it. So DEFAULT_HOSTNAME=rouge-???? alone would give a new name at every start. Next smallest: also /etc/hostname 'rouge-????' in the image, which the real systemd reads again and fills in from the real ID
- 2026-12-27T05:43Z Built: /etc/hostname and DEFAULT_HOSTNAME 'rouge-????' in the image; E1 checks the name over a restart and against B0's machine, CA1 that a set name replaces it. Run 52064355856 (with T1947)
- 2026-12-27T06:10Z Run 52064355856, read from results.json: E1 pass (rouge-ff02 before and after the restart, the machine ID's default; B0's machine rouge-ebfa). CA1 pass (rouge-ca01, then the set name, also after the restart). CA2 to CA4 pass
- 2026-12-27T06:10Z checked: A computer that was never named has a name of its own, the same one after every restart
- 2026-12-27T06:10Z checked: It holds nothing that identifies the person or the device: no serial number, no account name
- 2026-12-27T06:10Z checked: A name given in Settings wins, and an image test shows both
- 2026-12-27T06:25Z Run 52064355856 green as a whole (39 min), image products and x86_64 lint too. Result: ready for the coordinator's review; a full run is still needed before a merge. Branch base/small-two, commit 1b07bf624
- 2026-12-27T06:25Z Read by the coordinator, code and raw results of run 52064355856 (193 results, none red): accepted. It lands with the tenth joint branch.
- 2026-12-27T06:25Z blocked: Accepted. It lands with the tenth joint branch, which is put together once the ninth is on main.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z done

## Result

On main since 2026-12-27 (cea48e6ac). A new computer is called rouge- and four hex digits, the same after every start; a name given in Settings wins (E1, CA1 and B0 green in 52073455947).
