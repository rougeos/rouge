---
id: T2068
title: Software — Supply the native catalog reader to the signed app build
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T13:19Z
parent: T1003
---

## Goal

In T1003 the owner chose the streaming reader maintained by Software. T992 and T1000 found that the base can build the Rust reader natively. Apps will supply its sources, dependency lock and cancellation behavior. Kit owns the package contract.

Please coordinate the offline input with Kit. Identify the smallest route to deliver a pinned binary built for the app runtime on each target. Keep the existing Flatpak refresh and service interface. No new runtime permissions or WebAssembly toolchain are requested.

## Done when

- [ ] Confirm where the reader source, pins and licenses belong and how the signed app build receives the right binary on each target.
- [ ] With Apps and Kit, verify the packaged reader starts from the installed sandbox on x86_64 and aarch64 when the fixture is available. Report blockers to Apps.
