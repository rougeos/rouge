---
id: T2239
title: Web view: the press that brings a window forward does nothing in the page
status: queued
owner: t1688-sharp-pages
area: kit
created: 2026-12-27
updated: 2026-12-28T03:26Z
parent: T2210
---

## Goal

When a person clicks a window that is behind another, a page inside it does nothing with that first press: it only brings the window forward (D213: web content is named there).

Today the page gets the press, so a click meant to come back to the browser can follow a link or press a button on the page.

T2210 gives each press the mark that it activated the window. The web view then keeps such a press, its movement and its release from the page. The wheel and the pointer's place reach the page as before.

## Done when

- [ ] A press that brings the window forward reaches nothing in the page: no link, no button, no caret, no selection; the next press does
- [ ] The wheel and the pointer's place reach the page in a window behind another, as before
- [ ] Checked with the real engine on both processor types and on macOS, seen red without the change

## Log

- 2026-12-28T03:26Z assigned: t1688-sharp-pages
