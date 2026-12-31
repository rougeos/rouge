---
id: T2086
title: Web view — Deliver a child page’s first visit to the right browser tab
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T14:46Z
parent: T503
---

## Goal

The browser sample in T1658 installs onVisit and onNewPage at creation. An offered child page already exists. How does the browser install the child’s own handlers before the first visit, including when that page opens another one?

In Apps T2084 Personal and Studio show the same site. Personal requests a child. The person switches to Studio before it arrives. A child accepted from Personal must keep that profile and report visits to its own tab, even if its opener then closes.

## Done when

- [x] State how a browser can adopt or decline an offered page. Cover the first visit, a nested request, an opener closed before delivery and releasing each page once.
- [x] Show how a child keeps its opener’s profile with another profile selected. Tell Apps which interface to use and which parts still await live engine support.

## Log

- 2026-12-27T14:45Z The interface is on the page (`kit/docs/proposals/web-view-component.md`, 2.3): a page that another page opens comes as an offer.
  - `accept(handlers)` gives it with its handlers in place before its first visit; `decline()`, or returning without an answer, closes it once.
  - It keeps its opener's profile, whatever is selected meanwhile, also when the opener is closed first.
  - Apps is told which shape to use, and that the link to the opener and the held events still need the live engine.
- 2026-12-27T14:45Z checked: State how a browser can adopt or decline an offered page. Cover the first visit, a nested request, an opener closed before delivery and releasing each page once.
- 2026-12-27T14:45Z checked: Show how a child keeps its opener’s profile with another profile selected. Tell Apps which interface to use and which parts still await live engine support.
- 2026-12-27T14:46Z done

## Result

A page that another page opens now comes to the app as an offer, with its own handlers in place before its first visit. The interface is in `kit/docs/proposals/web-view-component.md`, section 2.3. It is built with the web view's first version.
