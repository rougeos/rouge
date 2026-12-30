---
id: T2692
title: Web view: a sideways stroke that a page has no use for reaches the app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:25Z
parent: T2691
---

## Goal

Two fingers sideways over a web page scroll what can scroll there. Only a stroke that the page has no use for goes back or forward.

The owner, 2026-12-29, through the lead coordinator: "Because the cool things about the ones implemented by Chromium is that they interact seamlessly with horizontal page scrolling. So that is the bar."

Today a page takes every stroke, and the app never learns whether it was used.

## Done when

- [x] What the engine tells of a stroke that a page did not use is known from its interface, and written down with what it lacks
- [ ] A stroke over a carousel, a wide table or a wide block of code scrolls it and never goes back; at its end a new stroke does what Chromium does there
- [ ] A stroke over the rest of a page reaches the app from its first movement, as a stroke beside a page does
- [ ] A page that handles the wheel itself, or asks to keep its overscroll, keeps the stroke
- [ ] Checked with the real engine on Linux and on macOS, each check seen red without the change

## Log

- 2026-12-30T02:37Z started
- 2026-12-30T02:39Z Step 1: what the pinned engine (CEF 158.1.1, off-screen) tells of a stroke a page did not use.
  - Has: on_scroll_offset_changed (the main page's offset only, not an inner scroller); on_pre_gesture_event, which may show that a scroll was made of a wheel, not whether anything moved; send_wheel_event and send_gesture_event, which return nothing.
  - Lacks: any overscroll or wheel-acknowledgment callback (its header says so for wheels), any history-swipe setting that works off-screen, and any developer-tools message for overscroll.
  - Hook inside Chromium, not passed on: the renderer's overscroll report and wheel acknowledgment (RenderWidgetHostView DidOverscroll, what Chrome's own back swipe reads). It would need a build of Chromium: named only.
  - So: a small script of ours in an isolated world of every frame.
- 2026-12-30T02:39Z checked: What the engine tells of a stroke that a page did not use is known from its interface, and written down with what it lacks
- 2026-12-30T03:25Z Where it stands: the script and both sides of the line are written and work with the real engine on Linux arm64.
  - Carousel, wide table, code block, contain, a page that takes the wheel, right-to-left, nested and shadow scrollers give the expected answers; answers took 1 to 4 ms. A frame from another origin is still being made to pass.
  - Now: compile check of the framework side, then the first push for the demo (within the hour). Prop: hasFreeStrokes on WebView.
