---
id: T3177
title: Web view: a page's own pointer picture is never shown in a window with a frame
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:17Z
---

## Goal

In Cosmos on image 43, a page's own pointer picture (`cursor: url(…)`) shows our arrow as long as the window is framed by our compositor. When the window fills the screen, the picture shows.

Smallest example: a page with a box whose style is `cursor: url(red.png) 16 16, auto` over a 32×32 red picture. Open it in Cosmos and move over the middle of the box. The arrow stays. Press the green button and move there again: the red square shows.

Seen in an x86_64 virtual machine: arrow 4 of 4 in the framed window, the picture 4 of 4 with the window filling the screen (hosted run 53227074519). The 35 named CSS cursors are not affected.

Where: the window's rim (`kit-rim`, `kit/crates/backend-rune/src/shape.rs`, `rim`) is an element over the whole window. `judge` in `kit/crates/backend-rune/src/surface.rs` takes the picture only where the topmost element at each point is the surface's own, and `SEE_THROUGH` names `kit-overlays` alone. That the rim is the element found there is read from the code; the runs show that the picture depends on whether the rim is drawn. The same line is on main with desktop 95.

The hosted screen check of the web view was green, so it likely runs without a rim; not looked at.

## Done when

- [ ] A page's own picture shows over the web view in a framed window on the installed desktop, in a check that is red before
- [ ] It is still the arrow over anything of ours that is drawn over the page
