---
id: T2086
title: Web view — Deliver a child page’s first visit to the right browser tab
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T14:17Z
parent: T503
---

## Goal

The browser sample in T1658 installs onVisit and onNewPage at creation. An offered child page already exists. How does the browser install the child’s own handlers before the first visit, including when that page opens another one?

In Apps T2084 Personal and Studio show the same site. Personal requests a child. The person switches to Studio before it arrives. A child accepted from Personal must keep that profile and report visits to its own tab, even if its opener then closes.

## Done when

- [ ] State how a browser can adopt or decline an offered page. Cover the first visit, a nested request, an opener closed before delivery and releasing each page once.
- [ ] Show how a child keeps its opener’s profile with another profile selected. Tell Apps which interface to use and which parts still await live engine support.
