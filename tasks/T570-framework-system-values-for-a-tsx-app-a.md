---
id: T570
title: Framework: system values for a TSX app, a typed source over a helper of ours
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T19:14Z
---

## Goal

A TSX app reads and sets system values through typed sources of the framework's, fed by a helper process of ours (D228, from the study of T556, kit/docs/proposals/system-values.md).

First the battery and power read, which Settings asks first and the bar shows today from the kernel's files; then the sound: the default output's volume and mute, read and set, for the bar's volume step (T555, step 2) and Settings' Sound.

What the study did not measure is measured here: a real app with a window, x86_64, a real system bus and battery, and a write.

## Done when

- [ ] The package (useSystemValue, useSystemWrite, the power source) and the helper, in a Cargo workspace of its own, on Tokio; the helper's crates listed one by one with their licences before they are added
- [ ] The line protocol between the package and the helper carries a version on its first line; a helper that ends shows the value as unknown and is started again after a pause
- [ ] A check: 0 wakeups in 10 s at rest in the app and in the helper, on both architectures; an app that asks for nothing starts no process and loads nothing
- [ ] The bar reads its battery through it, with no battery told apart from no service
- [ ] The sound family: the default output's volume and mute read, followed when set elsewhere, and set, with a refusal shown in the service's words
- [ ] changes.md has it as New, and the apps coordinator is told
