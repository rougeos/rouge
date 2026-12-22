---
id: T556
title: Framework: how a TSX app reads and sets system values (D-Bus services, the sound server)
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T17:51Z
---

## Goal

The menu bar needs values no TSX code can read today: the volume (PipeWire, no D-Bus interface), the players (D-Bus), the brightness (D-Bus and the kernel's files). Settings will need many more: the network, Bluetooth, displays, power, accounts.

The owner decided on 2026-12-22 (D224) that an app is all TSX or all Rust for now. So an app's own Rust beside its TSX is not an answer the coordinator may pick alone.

Three ways, to study with what each costs:

- The framework offers the system's interfaces itself (a D-Bus binding and a small set of typed hooks, in a module loaded only by an app that asks). The Rust is the framework's, the app stays TSX.
- A helper process of ours that an app starts and reads as lines of JSON. Nothing native in the app; a crash of the helper cannot take the app down.
- An app's own Rust for data, loaded by the framework. This is part of what D224 deferred, so it is the owner's to reopen.

What is not known: what Settings needs first (the apps coordinator's list), what a sandboxed app may reach at all (the OS coordinator's ceiling for the session and system buses), the cost of each in memory and start time for an app that uses none of it.

## Done when

- [ ] A short written study: the three ways against the bar's four values and Settings' first screens, with measured start time and memory where a prototype is cheap, and what a sandboxed app may reach, from the OS coordinator
- [ ] The coordinator's recommendation; a question to the owner only if it touches D224
- [ ] Placed before the bar's volume step (T555 step 2) and told to the apps coordinator
