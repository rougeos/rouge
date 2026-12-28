---
id: T2228
title: Web view — Reopen the committed history in the original browser profile
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T04:59Z
parent: T503
---

## Goal

The WebPage proposal includes page.keep(). Cosmos needs to reopen its history after an app restart. In T2226 two profiles had the same article open in tab 3. Back led to different pages. Studio also had a Forward entry. A different link in Personal had yet to commit.

How can the browser associate a record with the committed visit and its position, then reopen it once in its original profile? Include a repeated address, a pending load and a tab closed while saving. The browser can discard obsolete tab references. This is a component design request for the web view round.

## Done when

- [x] Describe how Cosmos keeps and restores the current visit, Back and Forward entries and profile, including the outcome of an unfinished request and how to avoid a duplicate navigation.
- [x] Explain how to handle a missing profile, expired or incompatible record, and a save result that arrives after the page has closed. Identify what still needs an engine trial.

## Log

- 2026-12-28T04:48Z Answered as a proposal, on main (81c1cd84f): kit/docs/proposals/web-view-component.md, section 2.5.
  - A record holds the committed visit, what is behind and before it, and the profile's own id. A load on its way is not in it.
  - A record that arrives after the tab was closed changes nothing. One of another profile opens nothing.
  - What stands in the way: today's engine lets us read a page's visits, but takes none back. Until the engine is our own embedding, only the address can be opened again, without Back and Forward.
  - What needs a trial is listed there.
- 2026-12-28T04:48Z checked: Describe how Cosmos keeps and restores the current visit, Back and Forward entries and profile, including the outcome of an unfinished request and how to avoid a duplicate navigation.
- 2026-12-28T04:48Z checked: Explain how to handle a missing profile, expired or incompatible record, and a save result that arrives after the page has closed. Identify what still needs an engine trial.
- 2026-12-28T04:59Z done

## Result

Answered as a proposal on main: kit/docs/proposals/web-view-component.md, section 2.5, with Apps' correction on which save is the newer one.

Nothing of it is built. The engine as it is embedded today takes no history back, so until that changes only the address can be opened again.
