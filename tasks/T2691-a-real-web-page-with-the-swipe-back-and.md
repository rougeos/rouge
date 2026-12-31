---
id: T2691
title: A real web page with the swipe back and forward, to try on the Mac
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T05:20Z
parent: T973
preview: canvas kit/t2691-web-page: A web page: swipe back and forward
priority: high
---

## Goal

The owner, 2026-12-30, through the lead coordinator: "Can I see a demo of the webview and the swipe gestures in a task?"

Open Preview on this task opens a window on the Mac with a real web page: links can be followed, and two fingers sideways go back and forward, with the looks of T973 to choose from. Nothing has to be set up by hand.

## Thread

- 2026-12-31T00:50Z agent, iteration 1: Here is the real web page you asked for, with the swipe: press Open Preview.
  - Follow a link, then swipe two fingers to the right to go back, and to the left to go forward. It counts when you lift.
  - It works over the page itself and beside it. Over the carousel, the wide table or the wide code, the swipe scrolls that first, and goes back only from its start.
  - Choose the round button or the edge tab at the top. The page that slides over is not offered here: a web page gives no picture of the page before it.
  - A script made real trackpad strokes over it on a Mac, and all did the right thing. Real fingers have not tried it yet.
  - One fault is left, the same as in T973: about 1 swipe in 15 may scroll instead. The repair is being made.
  - your turn: Does it feel right over a web page?
  - Round button or edge tab?
- 2026-12-31T02:53Z agent: The last fault is repaired here too: a swipe that begins a little up or down goes back and forward over the page. Close the preview and open it again.
  - It was tried with scripted strokes on a Mac, over the page, a text field, a frame, the carousel, the table and the code.
  - The questions of iteration 1 stay the same.
- 2026-12-31T05:12Z owner: So this is implemented in our own code and not Chromium? Can we have an example of a page with horizontal scrolling to see how both interact? Also, it uses our standard prev/next gesture component? (I still have some updates to make to that one, so just want to check).
- 2026-12-31T05:14Z agent, iteration 2: A page that scrolls sideways is in the preview now. If it is open, press Reload in its window; else Open Preview.
  - "A year on the coast", the first link, is wider than the window as a whole. "Tides at the north beach" has a carousel, a wide table and wide code inside an ordinary page.
  - How the two work together: the page scrolls first. Only a new swipe, begun when nothing there can scroll that way any more, goes back or forward. So in the middle nothing goes back by accident.
  - Is it our code and not Chromium's? The swipe, its arrow and when it counts are all ours. Chromium scrolls the page, and a small script of ours asks the page whether it still has room to scroll.
  - Is it the standard gesture? Yes, the very same part as in T973, not a copy: its arrow, its distances and its feel. So make your changes there, and this one gets them too.
  - The wide page itself was not tried with a real trackpad yet; the rule for it passed our check with the real engine.
  - your turn: how does it feel over a page that scrolls? And tell me your changes to the gesture, here or in T973.
- 2026-12-31T05:18Z owner: Ok yeah that works. But yeah the gestures in chrome are glitchy, I'm not sure we're forwarding events correctly. That's a different problem though, we're good for gestures. Webview should be able to enable them or not

## Done when

- [ ] Open Preview opens a real web page on the Mac with no step by hand, and says what it does while it prepares
- [ ] Two fingers sideways go back and forward in the page, with the round button and the edge tab to choose from, and the sliding page if a picture of the other page can be had
- [ ] A page that scrolls sideways under the fingers scrolls, and does not go back
- [ ] The owner has tried it

## Log

- 2026-12-30T02:36Z started
- 2026-12-30T02:38Z priority: high
- 2026-12-30T02:39Z Started. Found: the swipe prototype's branch (kit/t973-swipe-main) holds only the app's files, not the part in the renderer that reports a swipe, so its entries to try do not answer fingers. This branch takes that part from kit/t973-back-swipe.
- 2026-12-30T02:47Z From T2689 (the web engine's compile check), for one key of the engine's program:
  - I propose your `dev/web-engine key` as the one script, with two entries more in SOURCES: `kit/design/theme.css` and `kit/.cargo`.
  - theme.css is compiled into the program (kit-core includes it; rustc's dep-info names it, seen on T2689's check), so today a theme change keeps your key and takes a stale program.
  - A Linux artifact's name would add the system, processor and the box's set-up: kit-web-engine-linux-<arch>-<box tag>-<key>. Please answer here or in T2689.
- 2026-12-30T02:49Z Built so far, on the branch: a small browser over a real page (address, Back, Forward, Reload, three pages of our own with a carousel, a wide table and wide code), the swipe with the round button or the edge tab, and a launcher that sees an entry shows a web view and gives it the engine. The native part and the engine are being built on a hosted Mac; it will be tried on the macOS 27 test machine.
- 2026-12-30T03:11Z Tried on the macOS 27 test machine with the real engine, by the same script the button runs: the window opens 2 to 5 s after the press and the page draws within about 2 s more.
  - Works: link, Back, Forward, Reload, a typed address; strokes on the strips beside the page go back and forward; short and slow or taken back does nothing; short and quick counts; round button and edge tab; closing the window ends the engine.
  - Not yet: a swipe over the page itself only scrolls the page (T2692, being built). The sliding page is left out: the app cannot get a picture of the page you came from.
  - Found and fixed in the branch, not yet tried again: Escape did not take a swipe back while the page had the keyboard.
- 2026-12-30T03:25Z preview: canvas kit/t2691-web-swipe: A web page: swipe back and forward
- 2026-12-30T03:25Z Ready for the coordinator's look: Open Preview is set, and this Mac has the module and the engine, so the window opens in seconds.
  - Tried again on the macOS 27 test machine: Escape now takes a swipe back while the page has the keyboard; light and dark pictures looked at.
  - Still waiting on T2692 for the swipe over the page itself: it has no commit yet.
- 2026-12-30T03:25Z Looked at by the coordinator (pictures from the Mac test machine): the small browser, its pages, the round button and the edge tab are right, and the carousel scrolls without going back.
  - It is not shown to the owner yet: a swipe over the page itself does nothing so far, and that is what was asked for. It waits for T2692.
  - The entries to try of T973 ignore fingers in their preview, since that branch lacks the change to the renderer. This demo has it.
- 2026-12-31T00:49Z A swipe over the page itself now works, on kit/t2691-web-page (025ec3dcb); the preview's branch is not moved.
  - Real strokes in the focused canvas on the macOS test machine: back and forward over page text in both shapes; a carousel, a wide table and wide code scroll, and go back only from their start.
  - A box that takes the wheel itself and one that contains its overscroll keep their strokes.
  - Still judged at the first movement; the 4 pt rule follows.
- 2026-12-31T00:50Z preview: canvas kit/t2691-web-page: A web page: swipe back and forward
- 2026-12-31T02:39Z Piece A on kit/t973-four-points: the web view judges at 4 pt too, and the page gets every movement. Preview branches not moved; waiting for the coordinator to look.
- 2026-12-31T05:20Z The owner, in the thread, 2026-12-31T05:18Z: "Ok yeah that works. But yeah the gestures in chrome are glitchy, I'm not sure we're forwarding events correctly. That's a different problem though, we're good for gestures. Webview should be able to enable them or not"
  - Settled: the swipe over a real page, as in iteration 2.
  - To build with T973: the web view takes whether the swipe is on, as a prop of the app's.
  - The glitches in the page's own gestures are a task of their own
