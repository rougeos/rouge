---
id: T2239
title: Web view: the press that brings a window forward does nothing in the page
status: in-progress
owner: t1688-sharp-pages
area: kit
created: 2026-12-27
updated: 2026-12-28T08:33Z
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
- 2026-12-28T05:51Z started
- 2026-12-28T05:51Z Begun: the plan is accepted (every button; moves during that press reach the page as the pointer's place only).
- 2026-12-28T06:03Z Built on kit/t2239-first-press: a surface gets no press of the press that brings its window forward. The check reads what the surface's producer got; hosted run under way.
- 2026-12-28T07:43Z The Linux check is green but for the right button: a right press sent with its release is often taken as an ordinary one. On macOS the right press after a swallowed one is swallowed too. Both being measured on hosted runners.
- 2026-12-28T08:23Z Linux surface check green with each part seen red (hosted). Real page on Linux: nothing of the first press reaches it; a drag and a link in front are being checked against main. macOS run under way.
- 2026-12-28T08:33Z Merged main (4261f42b6); whole kit run with macOS started, and one more real-page run with the change taken out. Seen apart from this task: in a real page a drag selects no text and a fragment link of a data page is not followed, with and without the change.
