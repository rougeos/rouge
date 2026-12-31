---
id: T2900
title: Sliders: two fingers on the trackpad move the brightness and volume
status: in-progress
owner: t2900-slider-swipe
area: kit
created: 2026-12-31
updated: 2026-12-31T08:42Z
---

## Goal

The owner, 2026-12-30, using the M1 laptop: "In notification center, let me swipe with two fingers on the brightness/volume sliders to move their values."

With the pointer over one of these sliders, a swipe with two fingers changes its value directly, without pressing on it first.

## Done when

- [ ] In the panel that opens at the right end of the menu bar, a swipe with two fingers over the brightness or the volume slider moves its value, and the value follows the fingers.
- [ ] The panel does not scroll during such a swipe, and a swipe that began on the panel's list goes on scrolling it when it comes over a slider.
- [ ] The owner has tried it on the M1 laptop.

## Log

- 2026-12-31T07:55Z assigned: t2900-slider-swipe
- 2026-12-31T08:01Z started
- 2026-12-31T08:01Z What macOS does, from public pages: Apple documents only dragging these sliders. That its sound and brightness sliders take a two-finger swipe is from memory and forum posts; up and down is not settled. Chosen: sideways only, up and down scroll, nothing coasts; on for the Control Center bars, the menu's volume row and sliders that ask.
- 2026-12-31T08:02Z Built and pushed kit/t2900-slider-swipe at 91aa8bd: onSwipe in the kit, Slider isSwipeable, Control Center bars, menu volume row. Hosted runs started: 52927960559 (arm64), 52927979230 (x86_64), 52928002505 (without the component changes, expected red).
- 2026-12-31T08:42Z Hosted runs at 91aa8bd: typecheck, unit tests, core and swipe tests, slider, main and sound-menu parts pass on arm64 and x86_64 (52929439776, 52929462508); without the component changes the swipe checks of the panel and the menu are red (52928002505). The brightness check and the new slider-swipe part needed fixes in the checks; rerunning at 4e3553c.
