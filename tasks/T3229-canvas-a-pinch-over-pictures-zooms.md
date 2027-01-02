---
id: T3229
title: Canvas: a pinch over pictures zooms choppily and goes on after the fingers leave
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:49Z
---

## Goal

The owner, 2027-01-02, in the thread of T2884: "Also, there's a slight canvas bug when there are images like that (or maybe because of blur). Zooming is very choppy and continues even after letting go of trackpad. Get another agent on that."

It was seen in Open Preview on the page "Trash in the dock (T2884): large", with a pinch on the trackpad. That page has ten drawn pictures in large sizes over colorful grounds.

What may be behind it, not measured yet:

- Each step of a pinch lays the page out again at a new scale
- A drawn picture may be made anew for every size on the way
- Steps that come faster than they are drawn are worked off one after the other, so the zoom goes on after the fingers have left

## Done when

- [ ] What makes a zoom step slow on the Trash's page is measured, not guessed
- [ ] On that page the zoom keeps to the screen's pace, and stands still within a frame or two after the last touch
- [ ] At rest the pictures are as sharp as today
- [ ] A check sends more zoom steps than can be drawn, and fails without the repair
- [ ] If the cause is in the library or the renderer, apps get the repair too

## Log

- 2027-01-02T09:47Z started
- 2027-01-02T09:49Z started
- 2027-01-02T09:49Z Reading done. Writing a probe that sends 60 pinch steps 8 ms apart under our compositor and reads the window's recorded frames; figures to come from hosted runners.
