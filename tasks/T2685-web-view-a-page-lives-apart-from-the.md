---
id: T2685
title: Web view: a page lives apart from the view that shows it
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T02:14Z
parent: T503
---

## Goal

In our browser a tab keeps its page, its history and what was typed in it while the layout around it changes. Today a page belongs to the view that shows it, and goes with it.

This is the first part of the agreed design (kit/docs/proposals/web-view-component.md, T1658): a page is an object, and a view shows it.

## Done when

- [ ] openWebPage, useWebPage, useWebState and WebView with a page do what the design says, for going to an address, back, forward, reload, stop and close
- [ ] The same page goes from one view to another with its history, its scroll place and a half-written form
- [ ] A page that no view shows stops drawing, and draws again when it is shown
- [ ] What a page opens by itself is offered to the app, and refused where nobody takes it
- [ ] Cosmos opens a page and goes Back with it, on Linux on both processors

## Log

- 2026-12-30T02:13Z started
- 2026-12-30T02:14Z Apps runs the real Cosmos trial (a link, then Back) on both Linux processors on the first usable branch, before this is closed.
