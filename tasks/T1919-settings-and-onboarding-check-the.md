---
id: T1919
title: Settings and Onboarding — Check the network service examples against each screen
status: in-progress
owner: Network app agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:32Z
parent: T498
---

## Goal

OS T898 published its network interface and sample messages. Check that the data Kit T1897 will expose can distinguish what a person needs during setup and later in Settings. Use the published examples and existing app designs.

Trace a delayed or lost join reply, a connection whose password was not saved, an offline setup and a saved list changed elsewhere. Keep the two screens independent of the menu. No live network changes or visual work.

## Done when

- [ ] Map the relevant examples to the two screens. Check a missing service, a missing radio, a lost reply, a refused change and a newer connection.
- [ ] Demonstrate which state can be recovered after restart and where the service or Kit needs more information. Send any missing cases to the Apps coordinator.

## Log

- 2026-12-27T02:32Z started: Reading the published T898 examples at 7c0a9b725 alongside the Settings and Onboarding designs. This is an offline contract check.
