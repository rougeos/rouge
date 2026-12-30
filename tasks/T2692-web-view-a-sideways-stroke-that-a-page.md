---
id: T2692
title: Web view: a sideways stroke that a page has no use for reaches the app
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:08Z
parent: T2691
---

## Goal

Two fingers sideways over a web page scroll what can scroll there. Only a stroke that the page has no use for goes back or forward.

The owner, 2026-12-29, through the lead coordinator: "Because the cool things about the ones implemented by Chromium is that they interact seamlessly with horizontal page scrolling. So that is the bar."

Today a page takes every stroke, and the app never learns whether it was used.

## Done when

- [x] What the engine tells of a stroke that a page did not use is known from its interface, and written down with what it lacks
- [x] A stroke over a carousel, a wide table or a wide block of code scrolls it and never goes back; at its end a new stroke does what Chromium does there
- [x] A stroke over the rest of a page reaches the app from its first movement, as a stroke beside a page does
- [x] A page that handles the wheel itself, or asks to keep its overscroll, keeps the stroke
- [x] Checked with the real engine on Linux and on macOS, each check seen red without the change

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
- 2026-12-30T03:41Z First version pushed: 487d2c81f1 on kit/t2692-web-overscroll. Its compile of the Node host and the surface tests is running now on the build machine; wait for the next line before merging.
  - For the demo (T2691): set hasFreeStrokes on the WebView. There is no new event: a free stroke arrives at what is around the view as an ordinary wheel stroke, from its first movement, so the existing swipe works as beside the page.
  - Then build the engine program from the merged branch (web-engine job, take): the script is in the engine program.
- 2026-12-30T03:45Z Ready for the demo: merge kit/t2692-web-overscroll at 6366766c96 (code in 487d2c81f1).
  - The Node host compiles, the four new stroke tests pass; the real engine on Linux arm64 gives the expected answers, a frame of another origin included.
  - Two composition tests in the surface tests fail, on main too (c8a8f46c8e): not from this change.
  - Not yet checked: macOS, x86_64, the behaviour check with the stand-in.
- 2026-12-30T04:05Z Real engine on hosted Linux, arm64 and x86_64: every case right but the reversed row, which was my test page (fixed, running again).
  - Answers: median 1.1 to 1.2 ms, p99 2 to 6 ms. One first answer after a load took over the 100 ms limit (x86_64): that stroke stays the page's.
  - Hosted Mac: the demo (T2691) has the first turn. I start mine once its engine build has run; say so here or in T2691 when it has.
- 2026-12-30T04:17Z Head is now a1b70a5538 on kit/t2692-web-overscroll; it merges cleanly into kit/t2691-web-swipe.
  - Real engine on hosted Linux arm64 and x86_64: all cases pass. The behaviour check with the stand-in passes, and fails without the prop.
  - From first movement to first picture, sideways: 1.9 to 2.3 ms without the prop, 9.7 to 10.1 ms with it; upright pays the same.
  - Left: macOS run of the harness, the remaining red checks, the full kit run.
- 2026-12-30T04:53Z The four pieces of the web view (T2342, T2685, T2686, T2692) are being joined into one branch, kit/engine-line, on top of the 79th build. They are checked and landed together.
- 2026-12-30T04:54Z Red checks started on hosted arm64 at a1b70a5538: no watch gh-52682340746, no overscroll-behavior check gh-52682364755, no defaultPrevented gh-52682387259, branch in on_wheel_any off gh-52682413924. Hosted Mac harness gh-52682490083 (T2691's engine build has had its turn).
- 2026-12-30T05:07Z checked: A stroke over a carousel, a wide table or a wide block of code scrolls it and never goes back; at its end a new stroke does what Chromium does there
- 2026-12-30T05:07Z checked: A stroke over the rest of a page reaches the app from its first movement, as a stroke beside a page does
- 2026-12-30T05:07Z checked: A page that handles the wheel itself, or asks to keep its overscroll, keeps the stroke
- 2026-12-30T05:07Z checked: Checked with the real engine on Linux and on macOS, each check seen red without the change
- 2026-12-30T05:07Z Remaining red checks seen, all at a1b70a5538 on hosted arm64.
  - Surface tests (gh-52682413924): 5 of 5 pass as pushed; with the branch in on_wheel_any off the 4 stroke tests fail.
  - Real engine: no watch 30 cases fail (gh-52682340746); no overscroll-behavior check, contain and rootnone fail (gh-52682364755); no defaultPrevented, handles fails (gh-52682387259).
  - Hosted macOS (gh-52682490083): every case passes; with the watch off the carousel fails at both ends.
  - macOS answers: median 1.7 ms, p90 9 ms, p99 81 ms. In the timing run one or two of 30 took over the 100 ms limit.
  - Ticked 2 to 5. Not seen by anyone: fingers on a real page in a window (the demo, T2691). The full kit run is made on the joined branch.
  - Head is e8ca868534: one docs commit (the macOS figures), no product code.
- 2026-12-30T05:07Z All checks are seen red without their part, and the harness passes on hosted macOS. Head e8ca868534; it goes with the joined web view line.
  - Kept as they are: a page that is watched scrolls on its main thread (about 7 ms more to the first picture on Linux, less than a frame), and the wait for a page's answer ends at 100 ms.
  - Left: the full run on the joined branch, and fingers on a real page in a window, which is the demo (T2691).
- 2026-12-30T06:22Z Joined with the other three web view pieces on kit/engine-line (a797838ef0). The real-engine checks of all four passed on hosted arm64 and x86_64. The branch is not landed.
  - One strokes check failed on x86_64 in the branch's own run; a fix to the check (4fb0ef731b) is being rerun.
- 2026-12-30T06:23Z The joined web view line (T2342, T2685, T2686, T2692) is with both outside readers now. One of its questions is what a person sees with a page that is busy for seconds: the wait for its answer costs up to 100 ms at each stroke.
- 2026-12-30T06:26Z First outside reading of the joined line: eight points, six to repair before it lands. The two a person would notice: a busy page may hold the window up at one stroke only and not at each, and Cut never removes text other than what it copied.
- 2026-12-30T06:34Z Second outside reading done. It confirms the first and adds small repairs of the same kind; they are with the agent, and the full run follows them.
- 2026-12-30T10:08Z done

## Result

A sideways stroke that a page has no use for reaches the app, so that it can go back and forward. On main with the 80th build of the desktop (2ccd649152).
