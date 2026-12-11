---
id: D17
title: Local builds and boot tests run on the development Mac for now
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs: []
---

# D17: Local builds and boot tests run on the development Mac for now

Local builds and boot tests run on the owner's development Mac for now, not on a remote machine.

**Status:** decided on 2026-12-10 by the owner. An operational decision.

## Context

A remote Mac was tried as a build host. It turned out to be a macOS virtual machine, and nested virtualization is not available inside a macOS guest, so it can run neither OrbStack's Linux machines nor accelerated QEMU. A Linux virtual machine on the remote machine's physical host remains an option for later.

## Why

The remote machine cannot run Linux virtual machines. The owner: "Alright, keep using this machine for now."

## Costs and accepted consequences

Local builds and boot tests compete for the one development machine's memory and CPU.

## Supersedes and superseded by

Nothing. It closed open question Q39.

## Where the detail lives

[AGENTS.md](../AGENTS.md), section "Targets and infrastructure".
