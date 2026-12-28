---
id: T1688
title: Web view: a page is painted at the screen's scale on Linux
status: done
owner: t1688-sharp-pages
area: kit
created: 2026-12-26
updated: 2026-12-28T06:57Z
parent: T1656
---

## Goal

On Linux a web page is painted with one pixel a point where the screen has two, so its text is soft. On macOS it is right.

- The engine asks us for the screen's scale, is told 2, and paints at 1 all the same. Forcing the scale from its command line changes nothing (T1660).
- It is the same with frames from the processor and with frames from a graphics card, seen on one of the two real machines.

First look at what the engine's off-screen mode reads on Linux when it makes its picture, and at which moment. If only our own embedding can repair it, say so with the place in the source.

## Done when

- [x] On Linux a page in a view at scale 2 is painted with two pixels a point, on an open view and on a new one, at whole and at broken scales
- [x] The view's own check of it (web-probe) passes on both processor types
- [x] The cause is written in the page on frames (kit/docs/proposals/web-view-frames.md)

## Log

- 2026-12-28T03:26Z assigned: t1688-sharp-pages
- 2026-12-28T03:26Z started
- 2026-12-28T03:26Z Begun, with T2239 after it: first the cause, from the engine's public source and a trial with the pinned engine, then the repair.
- 2026-12-28T03:27Z Read the pinned engine's public source: on Linux, when the compositor offers fractional scaling, Chromium replaces the scale we answer with the scale of the view's window, and an off-screen view has none, so it is 1. Trial gh-52217038397 runs the probe as it starts today and with that feature off.
- 2026-12-28T04:03Z Cause proved (hosted run gh-52219896175, arm64, pictures through memory): as it starts today a page is 380x836 at every scale asked (12 of 13, only the scale check fails); with the engine's feature WaylandFractionalScaleV1 off it is 475x1045 at 1.25, 570x1254 at 1.5, 665x1463 at 1.75, 760x1672 at 2 (13 of 13), in the app's process and apart. Waiting for the coordinator before the repair.
- 2026-12-28T04:04Z The cause is shown with a control: the engine asked the page's window for the scale, and an off-screen page has none. With one switch it takes ours: 1.25, 1.5, 1.75, 2 and back to 1, in an open view. The repair is agreed, with checks for odd sizes, clicks, the caret and a select's list.
- 2026-12-28T04:07Z The engine asked the page's window for the scale, and an off-screen page has none. It takes ours now (a switch on Linux only), with web-probe's new check of every scale. Hosted runs gh-52221743949 (arm64) and gh-52221756457 (x86_64) run it, with the switch put back as the fault.
- 2026-12-28T04:40Z Scale check, arm64 and x86_64 (gh-52223182538, gh-52223186000): every picture, press and list is right at 1 to 2; with the switch put back 27 checks go red on both. Two things left: the caret is never reported (looking at why, gh-52225863417), and at 1.25 a 381 wide view's page is 382 wide, since the picture is rounded up to whole pixels.
- 2026-12-28T05:46Z Ten rounds of the scale check in both ways, on arm64 and x86_64: 40 of 40 green (gh-52232378865, gh-52232383357). The one odd caret reading was the check's: its script reached the page before the press did; it now waits for the page to say it had the press.
- 2026-12-28T05:47Z The one line that was now and then red is explained: the check read the caret before its own press had come to the page. It waits for the press now: 20 of 20 rounds are green on each type of processor (gh-52232378865, gh-52232383357), and without the wait it is red again. The branch's whole run is under way; then it goes into the next build.
- 2026-12-28T05:51Z checked: On Linux a page in a view at scale 2 is painted with two pixels a point, on an open view and on a new one, at whole and at broken scales
- 2026-12-28T05:51Z checked: The view's own check of it (web-probe) passes on both processor types
- 2026-12-28T05:51Z checked: The cause is written in the page on frames (kit/docs/proposals/web-view-frames.md)
- 2026-12-28T05:51Z Handed in to the coordinator: branch kit/t1688-sharp-pages at 19f4ac16a1, kit run 52232386626 green. Not measured: frames from a graphics card.
- 2026-12-28T05:57Z In the next build, whose whole run is under way (52235475807). I read the change, the twenty rounds on each type of processor and the branch's own run.
- 2026-12-28T06:25Z done
- 2026-12-28T06:57Z Seen with a real graphics card too, by the base's coordinator: web pages are sharp at both screens tried, and nothing was left behind after the end.

## Result

On main with the fifty-first build (31662a925). A web page is drawn at the screen's own scale on Linux, at whole and broken scales, on an open view and on a new one.

The whole run 52235475807 is green on both processor types and on macOS.

Not seen yet with a graphics card: a pack for the base's test computer is being made.
