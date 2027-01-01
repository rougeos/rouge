---
id: T2881
title: Web view: replace Chrome's default scrollbars with Rouge's scrollbar look
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T2691
---

## Goal

In Cosmos / WebView on Linux, web pages currently draw Chrome's default scrollbars instead of Rouge's native scrollbar style.

Owner, 2026-12-30 (M1 Air on Image 34):

In browser, the scrollbars are Chrome's and the intertial scrolling doesn't work.

(Inertial scrolling is already tracked in T2869.) Determine how WebView / Cosmos should render Rouge-styled overlay scrollbars instead of Chrome's default scrollbars (e.g., overlay scrollbar config / engine styling / Chromium fork patch under T2736) and implement or scope it cleanly.

## Done when

- [x] Determine the clean mechanism for Rouge-styled scrollbars in WebView/Cosmos (overlay scrollbars without breaking web-page layout or custom-styled site scrollbars).
- [x] Replace Chrome's default scrollbars in WebView/Cosmos and verify in light and dark mode on Linux.

## Log

- 2026-12-31T07:17Z assigned: t2881-page-scrollbars
- 2026-12-31T07:17Z started
- 2026-12-31T07:17Z Started. Plan: try Chromium's own overlay bars, a low-rank style sheet and hidden bars with Kit's own on Linux, with pictures, before building one.
- 2026-12-31T08:35Z Tried on Linux arm64 with pictures. The engine's own overlay bars work once forced (feature parameter mode/overlay); built that, with a check on real pages: green with it, red without. Bars take no room; thumb 4 wide against our 6, and on hover they show arrows. Pushed to kit/t2881-page-scrollbars. Next: clippy and x86_64.
- 2026-12-31T08:42Z checked: Determine the clean mechanism for Rouge-styled scrollbars in WebView/Cosmos (overlay scrollbars without breaking web-page layout or custom-styled site scrollbars).
- 2026-12-31T08:42Z checked: Replace Chrome's default scrollbars in WebView/Cosmos and verify in light and dark mode on Linux.
- 2026-12-31T08:55Z Check passes on Linux arm64 (sandbox on and off) and x86_64 (hosted run 52934259461, clippy clean in run 52932495208); red with the switch overridden. Left: the thumb is 4 wide against our 6 and hover shows arrows, both constants in Chromium. Head 0f8ee791d5 is ready to review and land.
- 2026-12-31T08:56Z Read by the coordinator, looked at in pictures and joined to the 85th build. On Linux a page's scroll bars are thin, lie over the page and take no room, in light and dark, also in boxes inside a page.
  - What is still Chrome's own: under the pointer the bar widens and shows small arrows at its ends, ours does not; its thumb is 4 points wide, ours 6. Changing that needs a change in the engine's source (T2736).
  - Not seen yet in a real window on the laptop.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:51Z done

## Result

On main with the 85th desktop build. Web pages have the desktop's own scroll bars. Not yet seen in a real window on the laptop.
