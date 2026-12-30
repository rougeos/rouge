---
id: T2764
title: Wi-Fi — Report the IP addresses of the current connection to Settings
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T07:25Z
parent: T2757
---

## Goal

On the Air, Settings can confirm that Wi-Fi joined a network but cannot show the computer’s IP address on that network. Joined carries no IP address. A saved profile’s hardware address is a different value.

## Done when

- [ ] Tell Kit and Apps how Settings can read the current Wi-Fi addresses through the network service, including changes while still connected.
- [ ] Check a connection and a disconnect. A cable, VPN or previous Wi-Fi connection must not supply the address.
