---
id: T736
title: React: elements of an abandoned first try are never given back
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T11:27Z
---

## Goal

Found while repairing T733: when a Suspense boundary waits the first time it is shown, React gives up its first try and starts again. The elements our renderer made for that first try are never given back.

Measured: 42 nodes each time for a panel of 20 rows. An app that stays running without a window (Files, the shell pieces) collects them, and its clean-up at rest never comes, since something always seems to be in use.

Not known yet: whether other abandoned renders (an interrupted transition, an error caught by a boundary) leave elements behind the same way.

## Done when

- [ ] The cause is named: which elements React abandons without telling the renderer, in which cases (Suspense at first showing, an interrupted transition, a caught error), each with a count
- [ ] Abandoned elements are given back by an event or at the next commit, with no timer; a test counts the nodes after 50 such cases and finds none left, and fails without the repair
- [ ] The clean-up at rest of an app without a window comes after such a case

## Log

- 2026-12-23T11:27Z started
