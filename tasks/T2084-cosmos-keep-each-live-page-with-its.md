---
id: T2084
title: Cosmos — Keep each live page with its profile when the active profile changes
status: done
owner: apps-cosmos-pages
area: apps
created: 2026-12-27
updated: 2026-12-27T14:17Z
parent: T503
---

## Goal

Prepare the browser’s page ownership model alongside Kit T1658. The same site can be open in Personal and Studio. A late title, committed address or new page from one profile must stay with the tab that started it.

Use a private, nonvisual model with simulated pages and generated data. The T2058 design, the choice of Favorite behavior in T2064 and real navigation in T503 stay separate.

## Done when

- [x] Try switching profiles between a request and its response, closing and reopening an identically named tab, and a new page requested from a background tab. Keep both histories distinct.
- [x] Show the Kit calls the model would need, how a tab releases its page exactly once and which parts still need the engine. Use no live browsing or saved browsing data.

## Log

- 2026-12-27T14:13Z started: Trace simulated page events through two profiles. Check late replies after a switch, close and reopen, then compare with the proposed Kit interface.
- 2026-12-27T14:13Z Kit proposes a page with a fixed profile, ordered state and a separate callback for each committed visit. A new page arrives already created.
  - The trial will bind each callback to the page that created it. It must also handle a child delivered after its opener closes.
- 2026-12-27T14:14Z First replay passed with two profiles requesting the same site. A child opened in the background stayed with Personal after its opener closed.
  - The old tab’s queued reply and repeated close left the identically named replacement alone. A second child arriving too late was released.
- 2026-12-27T14:15Z The replay gave identical output twice, with four Personal visits, two Studio visits and one close each for five simulated pages.
  - The checks failed as expected in three variants that routed by the selected history, selected profile for a child, or tab slot alone.
- 2026-12-27T14:15Z checked: Try switching profiles between a request and its response, closing and reopening an identically named tab, and a new page requested from a background tab. Keep both histories distinct.
- 2026-12-27T14:15Z Recorded the proposed Kit calls and how the page is released once. The browser would invalidate the exact tab binding before calling close.
  - Kit still needs to show how an adopted child receives its first visit and later new-page callbacks, plus profile isolation and event ordering in the real engine. Only generated data was used.
- 2026-12-27T14:15Z checked: Show the Kit calls the model would need, how a tab releases its page exactly once and which parts still need the engine. Use no live browsing or saved browsing data.
- 2026-12-27T14:16Z Replayed the model independently. It matched the trace exactly, including four Personal visits, two Studio visits and one release for each of five pages. Asked Kit how an offered child gets its own handlers before its first visit. Actual site data and native release still need T503.
- 2026-12-27T14:17Z done

## Result

The generated example kept visits and child pages with their original profile, even when a slot was reused after Close. All five simulated pages were released exactly once. T503 still needs two real profiles and navigation on each target.
