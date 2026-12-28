---
id: T2273
title: Cosmos — Follow the article link and go Back on Linux x86_64
status: queued
owner: apps-cosmos-platforms
area: apps
created: 2026-12-28
updated: 2026-12-28T01:38Z
parent: T503
---

## Goal

Repeat the T2253 article visit on Linux x86_64 through the public WebView. Keep the same commit f3d466dcd, pinned engine and local pages for comparison with Linux arm64.

Use one focused hosted check. The coordinator handles the dispatch. Leave the design branches and the app unchanged.

## Done when

- [ ] Confirm the architecture, checkout, public view and local server. Compare title, address and both history directions initially, after the link and after Back. Record any preparation failure separately.
- [ ] Report the result and compare it with T2253. Identify what remains for a browser running on an installed system.
