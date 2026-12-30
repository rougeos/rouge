---
id: T2777
title: Web view — Keep a failed first address available on the error page
status: in-progress
owner: t2777-failed-visit
area: kit
created: 2026-12-30
updated: 2026-12-30T11:16Z
parent: T503
---

## Goal

Cosmos opens on about:blank. Type an HTTP address on a local port without a listener. The engine shows its connection error and the address field empties. A person needs to see the attempted address to correct it.

In desktop 80 run 52733539766, WebState.pending held the address, then WebState.error.address held it through the end of loading. Another loading cycle left about:blank with neither value. The title was the local host and Back was available. Switching profiles and returning also left the field empty. Correcting the address, following a link and going Back worked.

Give an app a reliable way to identify the failing visit while the error page is showing. Keep the address of a real document distinct from a failed request. Coordinate the interface with T503.

## Done when

- [ ] On the real Linux engine, a refused first visit remains identifiable after the engine finishes drawing its error page and after switching away and back.
- [ ] Check a corrected address, a later failure with an existing document, Stop, Back and a superseded load. A stale failure cannot replace a later document’s address.

## Log

- 2026-12-30T10:51Z Taken by the coordinator: an agent begins now, for Build 82.
- 2026-12-30T10:52Z assigned: kit-coordinator
- 2026-12-30T10:52Z started: Agent in branch kit/t2777-failed-visit.
- 2026-12-30T10:53Z Branch kit/t2777-failed-visit from joint-81. First a probe of the real engine on a hosted arm64 runner (gh-52734941913): what it says, in order, for a refused visit.
- 2026-12-30T11:09Z Probe on arm64 Linux (gh-52735913603). A refused visit: loading, failure with the address, title = host, end of the error page's load (no load start, no address change), loading ends. About 1 s later the error page loads again and gives up (aborted), which cleared WebState.error. The address stays the last real document.
- 2026-12-30T11:16Z Fix pushed (44a0e124a9): the engine says whether its own page about a failure is shown, and WebState.error follows that. Real-engine and stand-in checks are running on hosted runners, arm64 (with the red runs) gh-52738576697 and x86_64.
