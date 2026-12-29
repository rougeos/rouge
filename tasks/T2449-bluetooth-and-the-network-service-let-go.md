---
id: T2449
title: Bluetooth and the network service let go of the machine area when it is stopped by hand
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T10:59Z
parent: T2391
---

## Goal

On a running system the machine area can only be stopped once nothing uses it. UPower, the idle guard and the computer's own settings services stop with it by themselves (`PartOf=`).

BlueZ, rouge-bluetooth and rouge-network do not: a person never meets this, because a shutdown stops them in the right order. Only a repair by hand and two tests do (MS1, MS2, seen in run 52339767119).

Small, and it waits: it is a change of three unit files, for a later joint branch.

## Done when

- [ ] bluetooth.service and rouge-network.service stop with the machine area, as UPower and the idle guard do
- [ ] MS1 and MS2 pass without stopping either by name

## Log

- 2026-12-29T10:59Z started
