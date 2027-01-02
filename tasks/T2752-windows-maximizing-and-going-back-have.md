---
id: T2752
title: Windows: maximizing and going back have an animation
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2027-01-02T11:27Z
preview: canvas kit/t2752-maximize: Windows: maximize (try)
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Compositor: maximizing should have an animation. Let's review in a task first."

## Thread

- 2026-12-30T09:26Z agent, iteration 1: Maximizing a window and going back: a page to try. Press Maximize, or the window's green button. Play slowly shows it five times slower.
  - There are four ways, and Today to compare:
  - A Stretch: the window's picture is pulled to the new size. Text is narrower or wider for a moment.
  - B Zoom: the picture grows without being squashed, and its edges are cut off on the way.
  - C Reveal: nothing changes size, the window opens up around it. The old and the new text are seen on top of each other for a moment.
  - D Redraw: the app draws every step itself. It can lag behind in a slow app.
  - My pick is A, with "takes over at once": you never see text doubled. An app that is slow to answer would show a small jump on the way; "The app answers after" lets you see that.
  - Which way do you want, and is the speed (0.3 s) right?
- 2027-01-02T11:25Z owner: Redraw is ideal if we can maintain performance. So we'll see how it goes in practice. If it ends up being stuttery we might do something like the ipad where it cross blurs and stretches.
- 2027-01-02T11:27Z agent: Clear: redraw, where the app draws every step itself. It gets built that way and measured on the M1 laptop with real apps, a heavy one too.
  - If an app cannot keep up, the way out is the one you name: its picture stretches and cross-blurs into the new one. I measure both, so that you see figures and not a guess. I keep 0.3 seconds until you say otherwise.

## Done when

- [ ] The owner has seen ways to maximize a window and to go back, in a preview that moves, and chosen one
- [ ] It is on the desktop and holds 120 pictures a second on the M1 laptop

## Log

- 2026-12-30T09:25Z started
- 2026-12-30T09:25Z preview: canvas kit/t2752-maximize: Windows: maximize (try)
- 2026-12-30T09:25Z A page to try maximizing and going back is on kit/t2752-maximize, with its preview set.
  - Four ways (Stretch, Zoom, Reveal, Redraw) and today's jump, with a setting for how late the app draws. Nothing is built in the compositor, and nothing is posted to the owner yet.
- 2027-01-02T11:27Z The owner, in the thread, 2027-01-02 11:25Z: "Redraw is ideal if we can maintain performance. So we'll see how it goes in practice. If it ends up being stuttery we might do something like the ipad where it cross blurs and stretches."
  - Chosen: way D, the app draws every step. The way out if it stutters: the picture stretches and cross-blurs.
  - The speed of 0.3 seconds was asked about and not answered; it stays for the first build.
  - Next: the compositor sends the sizes of each step, and it is measured on the M1 laptop against 120 pictures a second, with a light app, a heavy one and one that is not ours.
