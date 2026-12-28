---
id: T2097
title: Cosmos — Keep a download when its tab has already closed
status: done
owner: apps-cosmos-pages
area: apps
created: 2026-12-27
updated: 2026-12-27T15:00Z
parent: T503
---

## Goal

A site opens a short-lived page. The page starts a download and opens another tab before it closes itself. The person switches profiles before the browser receives the page.

Replay both orders from Kit T2086 section 2.3 for the engine work in T2054. Show how to keep the original profile and the download without displaying an empty tab or changing the prototype.

## Done when

- [x] Exercise a download followed by a nested offer, then reverse the order. Deliver them only after the handler returns and before one final close notification.
- [x] Report the two traces Kit can check. Cover the already closed page, the surviving child and repeated close with no lost or duplicate actions. Include a replay and its limits.

## Log

- 2026-12-27T14:57Z started: Replaying the revised T2086 offer timing in both orders. The simulated tab stays hidden and owns its buffered events until onClosed.
- 2026-12-27T14:57Z Kit d5a5af37b separates page closure from the last callback. The trial keeps a hidden tab record until onClosed, with the download held separately by its profile.
  - With the visit first there are five placements to try for the nested visit. It can arrive on either side of the earlier page’s onClosed, and before or after the download when the offer came first.
- 2026-12-27T14:59Z Five schedules passed with Studio selected. The closed Personal page was never listed. Its held visit, download and nested offer arrived after the original handler returned and before one onClosed.
  - The nested page received its own visit after its own offer handler returned. It survived removal of the hidden page, as did the single simulated download. Repeated calls to close produced no extra release or notification.
- 2026-12-27T14:59Z checked: Exercise a download followed by a nested offer, then reverse the order. Deliver them only after the handler returns and before one final close notification.
- 2026-12-27T14:59Z My replay matched both reference traces. The model caught twelve intentional faults. The two sequences below are for Kit T2054. A is in Personal. Select Studio before A receives B. Accept B in Personal and keep it hidden because its current state is closed. Wait for A’s handler to return.
  - Download first. B reports a visit, a download, an offer of C, then one close. C visits once after its handler has returned, either before or after B’s close.
  - Tab first. B reports a visit, an offer of C, a download, then one close. C visits once after its handler has returned, before the download, between the download and B’s close, or after that close.
- 2026-12-27T14:59Z Replay with python3 -B build/t2097/run.py. Traces and limits are in build/t2097/trace.txt and notes.md.
  - After acceptance returned closed and the opener’s handler returned, the hidden page delivered visit → download → nested offer → onClosed, then in a separate run visit → nested offer → download → onClosed.
  - The nested acceptance returned live. Its visit could arrive before or after the hidden page’s close notification. Two isolated runs matched and twelve intentionally broken variants failed as expected.
  - All pages, requests and releases were simulated. Kit T2054 still needs to verify the real engine and download lifetime.
- 2026-12-27T14:59Z checked: Report the two traces Kit can check. Cover the already closed page, the surviving child and repeated close with no lost or duplicate actions. Include a replay and its limits.
- 2026-12-27T15:00Z done

## Result

Five simulated sequences kept the closed page hidden and delivered one download and a surviving tab to the original profile. Two replays matched and detected twelve intentional faults.

Sent Kit both orders for T2054. The engine must still confirm delivery and download lifetime. No live page or file download was involved.
