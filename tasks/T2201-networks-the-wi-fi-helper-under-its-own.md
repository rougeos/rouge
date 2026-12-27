---
id: T2201
title: Networks: the Wi-Fi helper under its own user
status: in-progress
owner: t1901-design
area: os
created: 2026-12-27
updated: 2026-12-27T22:17Z
parent: T1901
---

## Goal

The program that does the Wi-Fi handshake (wpa_supplicant) runs under a user of its own, with only the rights that it needs.

It is the part of the system that speaks with networks nobody knows. The trial of T1901 ran it this way through 140 joins and 140 moves between base stations, and 12 joins through NetworkManager, without a failure.

Nothing changes for a person, for Settings or for NetworkManager.

## Done when

- [ ] The Wi-Fi helper runs under its own user, with the two rights and the locks that the trial had
- [ ] The Wi-Fi tests with virtual radios are green on an image of both kinds, joins through NetworkManager included
- [ ] A wake from sleep, a radio switched off and on, and a restart of the helper join the network again
- [ ] On the test PC's own Wi-Fi card: it finds networks as before

## Log

- 2026-12-27T21:27Z started: Started: a branch from the fifteenth joint branch. The plan is the trial's page on the helper.
- 2026-12-27T21:34Z On the branch base/wifi-helper, from the fifteenth joint branch: the Wi-Fi helper under its own user, number 860
  - The settings are those of the trial, with /sys and the run folder read-only as well, as our own services have them
  - Tests to come from a first run: the Wi-Fi tests, a new one for the helper (NW24: started again, killed, started by NetworkManager, the radio off and on, a real sleep), and the locks' check (G22)
  - A script for the test PC's own card: lab/wifi-card.sh
- 2026-12-27T22:17Z The lab script tried twice in a test machine with virtual radios, on an image from before the change (runs 52174991636, 52177566330)
  - It lists networks with the helper as it comes and under its own user, and puts everything back each time
  - It counts only what the helper heard since it was started: the first version also counted what the kernel remembered
  - The first run of the branch's own image is still building
