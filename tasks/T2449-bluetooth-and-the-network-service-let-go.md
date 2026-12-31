---
id: T2449
title: Bluetooth and the network service let go of the machine area when it is stopped by hand
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T18:24Z
parent: T2391
---

## Goal

On a running system the machine area can only be stopped once nothing uses it. UPower, the idle guard and the computer's own settings services stop with it by themselves (`PartOf=`).

BlueZ, rouge-bluetooth and rouge-network do not: a person never meets this, because a shutdown stops them in the right order. Only a repair by hand and two tests do (MS1, MS2, seen in run 52339767119).

Small, and it waits: it is a change of three unit files, for a later joint branch.

## Done when

- [x] bluetooth.service and rouge-network.service stop with the machine area, as UPower and the idle guard do
- [x] MS1 and MS2 pass without stopping either by name

## Log

- 2026-12-29T10:59Z started
- 2026-12-29T11:25Z BlueZ, rouge-bluetooth and rouge-network now stop with the machine area and are started again when it is opened; committed locally, not pushed. Checked with real systemd and stand-in units, red without the change.
- 2026-12-29T11:25Z NetworkManager is left running on purpose, so it still has to be stopped by hand before the area. MS1 and MS2 are shortened and have not run on an image.
- 2026-12-29T11:33Z Written and read: Bluetooth and the network service stop with the machine's own area and come back when it is opened. Tried with stand-in services; its rows run on image 27.
- 2026-12-29T18:24Z checked: bluetooth.service and rouge-network.service stop with the machine area, as UPower and the idle guard do
- 2026-12-29T18:24Z checked: MS1 and MS2 pass without stopping either by name
- 2026-12-29T18:24Z Each point is shown by image 28's green run (52568480452) or by the code on main (5388602ded).
- 2026-12-29T18:24Z done
