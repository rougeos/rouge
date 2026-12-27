---
id: T2201
title: Networks: the Wi-Fi helper under its own user
status: queued
owner: t-network-notes
area: os
created: 2026-12-27
updated: 2026-12-27T21:25Z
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
