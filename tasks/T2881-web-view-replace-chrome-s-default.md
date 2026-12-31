---
id: T2881
title: Web view: replace Chrome's default scrollbars with Rouge's scrollbar look
status: in-progress
owner: t2881-page-scrollbars
area: kit
created: 2026-12-31
updated: 2026-12-31T07:17Z
parent: T2691
---

## Goal

In Cosmos / WebView on Linux, web pages currently draw Chrome's default scrollbars instead of Rouge's native scrollbar style.

Owner, 2026-12-30 (M1 Air on Image 34):

In browser, the scrollbars are Chrome's and the intertial scrolling doesn't work.

(Inertial scrolling is already tracked in T2869.) Determine how WebView / Cosmos should render Rouge-styled overlay scrollbars instead of Chrome's default scrollbars (e.g., overlay scrollbar config / engine styling / Chromium fork patch under T2736) and implement or scope it cleanly.

## Done when

- [ ] Determine the clean mechanism for Rouge-styled scrollbars in WebView/Cosmos (overlay scrollbars without breaking web-page layout or custom-styled site scrollbars).
- [ ] Replace Chrome's default scrollbars in WebView/Cosmos and verify in light and dark mode on Linux.

## Log

- 2026-12-31T07:17Z assigned: t2881-page-scrollbars
- 2026-12-31T07:17Z started
- 2026-12-31T07:17Z Started. Plan: try Chromium's own overlay bars, a low-rank style sheet and hidden bars with Kit's own on Linux, with pictures, before building one.
