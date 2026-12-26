---
id: T1769
title: Onboarding — Recover first start with choices from the installer
status: queued
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:01Z
parent: T497
---

## Goal

OS T1757 carries suggestions across from the USB stick. Onboarding has to distinguish them from confirmed answers after a restart. Compare the current setup example and the system’s actual computer answers with generated input.

Check what a person is shown on a preinstalled computer, after installing from a stick and after returning to a partially completed setup. Keep the design round and the unimplemented transfer interface separate.

## Done when

- [ ] Check missing, unsupported and partial suggestions, confirmed answers that differ, and a delayed earlier reading across restart. Include the supported accessibility choices. A suggestion never completes a step by itself.
- [ ] Use generated nonpersonal choices only. Show a replay, list any missing information for OS and distinguish existing behavior from the proposed handoff. No screen changes, account creation or writes to the computer.
