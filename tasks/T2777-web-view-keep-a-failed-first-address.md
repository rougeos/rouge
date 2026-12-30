---
id: T2777
title: Web view — Keep a failed first address available on the error page
status: done
owner: t2777-failed-visit
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
parent: T503
---

## Goal

Cosmos opens on about:blank. Type an HTTP address on a local port without a listener. The engine shows its connection error and the address field empties. A person needs to see the attempted address to correct it.

In desktop 80 run 52733539766, WebState.pending held the address, then WebState.error.address held it through the end of loading. Another loading cycle left about:blank with neither value. The title was the local host and Back was available. Switching profiles and returning also left the field empty. Correcting the address, following a link and going Back worked.

Give an app a reliable way to identify the failing visit while the error page is showing. Keep the address of a real document distinct from a failed request. Coordinate the interface with T503.

## Done when

- [x] On the real Linux engine, a refused first visit remains identifiable after the engine finishes drawing its error page and after switching away and back.
- [x] Check a corrected address, a later failure with an existing document, Stop, Back and a superseded load. A stale failure cannot replace a later document’s address.

## Log

- 2026-12-30T10:51Z Taken by the coordinator: an agent begins now, for Build 82.
- 2026-12-30T10:52Z assigned: kit-coordinator
- 2026-12-30T10:52Z started: Agent in branch kit/t2777-failed-visit.
- 2026-12-30T10:53Z Branch kit/t2777-failed-visit from joint-81. First a probe of the real engine on a hosted arm64 runner (gh-52734941913): what it says, in order, for a refused visit.
- 2026-12-30T11:09Z Probe on arm64 Linux (gh-52735913603). A refused visit: loading, failure with the address, title = host, end of the error page's load (no load start, no address change), loading ends. About 1 s later the error page loads again and gives up (aborted), which cleared WebState.error. The address stays the last real document.
- 2026-12-30T11:16Z Fix pushed (44a0e124a9): the engine says whether its own page about a failure is shown, and WebState.error follows that. Real-engine and stand-in checks are running on hosted runners, arm64 (with the red runs) gh-52738576697 and x86_64.
- 2026-12-30T11:53Z Real engine, both processors: all checks of the failed address pass (arm64 gh-52741375228, x86_64 gh-52740977343). With the old engine and page object the real checks fail: the failed address is gone after the engine's page loads again. A page that goes by itself to where nothing answers, or to a scheme nothing opens, gets the engine's page too. Last runs for the stand-in check: gh-52744201443, gh-52744231215.
- 2026-12-30T13:52Z checked: On the real Linux engine, a refused first visit remains identifiable after the engine finishes drawing its error page and after switching away and back.
- 2026-12-30T13:52Z checked: Check a corrected address, a later failure with an existing document, Stop, Back and a superseded load. A stale failure cannot replace a later document’s address.
- 2026-12-30T13:52Z Result: final head 44f6048bc1 on kit/t2777-failed-visit. WebState.error stays while the engine's page about a failure is shown; address stays the last document's.
  - Stand-in checks pass on both processors (arm64 gh-52744201443, x86_64 gh-52744231215); with the old page object three of them fail.
  - Apps tried this head with Cosmos on both processors: green (gh-52753745976, gh-52753773435).
  - Not checked: macOS, a full kit run, and the branch merged with newer work.
- 2026-12-30T13:54Z Read by the Kit coordinator and joined to Build 81 (kit/joint-81 at 2584f44128). It lands with that build's full runs.
- 2026-12-30T15:33Z done

## Result

On main with the desktop's 81st build (c0b80c9d85). It reaches a computer with image 33.
