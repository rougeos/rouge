---
id: T729
title: Files — Avoid sorting the same folder twice for Open and Save
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:35Z
parent: T725
---

## Goal

Two requests can receive exactly the same completed folder listing. In T725 each still paid to sort its own rows and build a name index. Compare reusing the ordered result with preparing each separately. Keep the first read synchronous and selection, history, drafts and search private to each view.

Start with identical unfiltered listings and sort order. Use the existing snapshot as the lifetime boundary and measure retained memory. Keep this an isolated experiment until the comparison warrants an app change.

## Done when

- [ ] Compare the real Files ordering rules in interleaved trials on the same host. Report actual sorts, time to both listings, cancellation delay, CPU and memory for one and two consumers, cold and warm.
- [ ] Check differing sort orders and searches, equal labels, byte keys, replacement, concurrent dialogs, eviction and a closed request. Preserve row identity and the existing first result.
- [ ] Identify the smallest worthwhile change with measured gains and costs, or explain why to leave the code as it is. Keep real portal and presentation timings separate.
