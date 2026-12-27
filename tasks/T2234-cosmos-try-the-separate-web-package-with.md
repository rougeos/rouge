---
id: T2234
title: Cosmos — Try the separate web package with both browser layouts
status: queued
owner: apps-cosmos-web
area: apps
created: 2026-12-27
updated: 2026-12-27T22:36Z
parent: T503
---

## Goal

Kit moved the web view and its types to a separate package in T2054. Try the two private Cosmos manifests from T2216 with that change and the navigation example from T2147.

Keep the public previews on sample pages. Separate what the current component can do from the proposed history and profile interface in T2184.

## Done when

- [ ] Show which dependencies and imports the two Cosmos examples need in Kit’s forty-sixth tree. Check a missing dependency and the working draft without changing the previews.
- [ ] Replay address entry and a layout change against the exported component with a generated host. Count visits and closes, and identify what still needs Kit or a real engine.
