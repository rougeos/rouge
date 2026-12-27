---
id: T2097
title: Cosmos — Keep a download when its tab has already closed
status: in-progress
owner: apps-cosmos-pages
area: apps
created: 2026-12-27
updated: 2026-12-27T14:57Z
parent: T503
---

## Goal

A site opens a short-lived page. The page starts a download and opens another tab before it closes itself. The person switches profiles before the browser receives the page.

Replay both orders from Kit T2086 section 2.3 for the engine work in T2054. Show how to keep the original profile and the download without displaying an empty tab or changing the prototype.

## Done when

- [ ] Exercise a download followed by a nested offer, then reverse the order. Deliver them only after the handler returns and before one final close notification.
- [ ] Report the two traces Kit can check. Cover the already closed page, the surviving child and repeated close with no lost or duplicate actions. Include a replay and its limits.

## Log

- 2026-12-27T14:57Z started: Replaying the revised T2086 offer timing in both orders. The simulated tab stays hidden and owns its buffered events until onClosed.
- 2026-12-27T14:57Z Kit d5a5af37b separates page closure from the last callback. The trial keeps a hidden tab record until onClosed, with the download held separately by its profile.
  - With the visit first there are five placements to try for the nested visit. It can arrive on either side of the earlier page’s onClosed, and before or after the download when the offer came first.
