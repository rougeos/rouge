---
id: D33
title: The hostname is stored in shared config
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
---

# D33: The hostname is stored in shared config

The machine's name (its hostname) is stored in the machine's shared config ([D30](D030-shared-config.md)).

**Status:** decided on 2026-12-10 by the owner.

## Context

The state model had proposed deriving the hostname from the hardware each boot, so that nothing needed storing. The owner: "Hostname can also be stored in config."

## Options considered

- Derive the hostname from the hardware each boot.
- Store it in shared config. Chosen.

## Why

No reason was recorded.

## Costs and accepted consequences

The name is set at first-boot setup and can be changed later; who may change it is proposed as administrators only (Q48). It is one of the three kinds of item in shared config, with Wi-Fi networks and Bluetooth devices ([D35](D035-share-wifi-bluetooth.md)).

## Supersedes and superseded by

Replaces the earlier proposal to derive the hostname from hardware. Refines [D30](D030-shared-config.md).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) sections 3.3 and 3.5.
