---
id: T1721
title: Store — Compare both listing readers on a published catalog
status: queued
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:28Z
parent: T1003
---

## Goal

The owner asked whether the Store can use the catalog reader Flatpak already uses. T1700 compared a streaming reader with the AppStream library on generated data. Both kept the same fields on a large example, but several small cases differed.

Compare them on one identical public Flathub catalog. The earlier T516 samples are gone. Use a repeatable snapshot for the two runs. Keep the data out of the repository. This is a comparison only. Leave packaging open.

## Done when

- [ ] Identify the sample by its version or digest. Compare the builds and the fields someone will see in the Store. Count disagreements and inspect representative cases with the current Store matcher.
- [ ] Measure reading time and peak memory on the same input. State the actual library version, what can be reused and any limits of the comparison. Leave a repeatable offline trial.
