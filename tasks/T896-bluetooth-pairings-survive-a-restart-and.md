---
id: T896
title: Bluetooth pairings survive a restart, and one writer for the keyboard's light
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T15:45Z
parent: T197
---

## Goal

Two faults that an account notices, both a few lines (T197, steps 1 and 4).

A paired Bluetooth device is forgotten at every restart: BlueZ keeps its pairings in memory. They belong in the machine's encrypted area (D35).

UPower lets any program of anyone set the keyboard's light. The power service (T601) is to be the only writer.

## Done when

- [ ] A pairing survives a restart, with nobody signed in
- [ ] If the machine's area does not open, Bluetooth still starts
- [ ] An account's call to UPower's keyboard light is refused, and the login service's own way still works
