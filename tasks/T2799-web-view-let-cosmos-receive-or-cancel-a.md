---
id: T2799
title: Web view — Let Cosmos receive or cancel a download when a tab closes
status: queued
owner: unassigned
area: kit
created: 2026-12-30
updated: 2026-12-30T16:04Z
parent: T503
---

## Goal

In Cosmos, open a local page that starts a download, opens a second tab and closes itself. The new tab should still open. The download belongs to the profile that started it.

T2097 checked both event orders with a model. The current web view gives Cosmos no download to accept or cancel. Test the live engine with a small file and a destination the app may already write. Deciding where a person saves files is separate. No new folder access is requested.

## Done when

- [ ] Give Cosmos a way to accept or cancel the download and observe its result through the public Kit interface. Keep the current refusal when no handler takes it.
- [ ] Repeat T2097 with a live local page. Check the file contents, cancellation, the surviving tab and the originating profile on both Linux architectures.
