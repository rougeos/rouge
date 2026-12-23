---
id: T725
title: Files — Measure Open and Save while another window is busy
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:29Z
parent: T659
---

## Goal

Exercise the D509 process choice before connecting a live portal. Run the real request controllers from T707 in one process alongside the folder cache, a busy browser and the controlled thumbnail readers. Start with generated small and large folders.

Use the same directory size as T717 for comparison. Separate controller measurements from window presentation, end-to-end opening and real picture decoding. Keep this independent of the design samples.

## Done when

- [ ] Measure time to a usable listing, event loop delays, cancellation and memory with one browser and two callers. Compare cold and warm cache runs to an idle baseline.
- [ ] Cancel before first listing and during a held read. Show the other request stays usable and no stale result can change it. Check cleanup after repeated requests.
- [ ] Report the largest delays, their likely cause and a focused next check. Record what remains for real windows, portal calls and decoder integration.
