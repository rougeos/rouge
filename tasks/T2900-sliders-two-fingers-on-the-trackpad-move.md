---
id: T2900
title: Sliders: two fingers on the trackpad move the brightness and volume
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
---

## Goal

The owner, 2026-12-30, using the M1 laptop: "In notification center, let me swipe with two fingers on the brightness/volume sliders to move their values."

With the pointer over one of these sliders, a swipe with two fingers changes its value directly, without pressing on it first.

## Done when

- [x] In the panel that opens at the right end of the menu bar, a swipe with two fingers over the brightness or the volume slider moves its value, and the value follows the fingers.
- [x] The panel does not scroll during such a swipe, and a swipe that began on the panel's list goes on scrolling it when it comes over a slider.
- [ ] The owner has tried it on the M1 laptop.

## Log

- 2026-12-31T07:55Z assigned: t2900-slider-swipe
- 2026-12-31T08:01Z started
- 2026-12-31T08:01Z What macOS does, from public pages: Apple documents only dragging these sliders. That its sound and brightness sliders take a two-finger swipe is from memory and forum posts; up and down is not settled. Chosen: sideways only, up and down scroll, nothing coasts; on for the Control Center bars, the menu's volume row and sliders that ask.
- 2026-12-31T08:02Z Built and pushed kit/t2900-slider-swipe at 91aa8bd: onSwipe in the kit, Slider isSwipeable, Control Center bars, menu volume row. Hosted runs started: 52927960559 (arm64), 52927979230 (x86_64), 52928002505 (without the component changes, expected red).
- 2026-12-31T08:42Z Hosted runs at 91aa8bd: typecheck, unit tests, core and swipe tests, slider, main and sound-menu parts pass on arm64 and x86_64 (52929439776, 52929462508); without the component changes the swipe checks of the panel and the menu are red (52928002505). The brightness check and the new slider-swipe part needed fixes in the checks; rerunning at 4e3553c.
- 2026-12-31T09:13Z Done on kit/t2900-slider-swipe at a59822cb. Hosted: slider-swipe, column and sound-menu 69 PASS 0 FAIL on arm64 (52934555074) and x86_64 (52934568344); red without the component changes (52934580785); typecheck and unit tests pass (52929439776, 52929462508); macOS compiles and the swipe unit tests pass (52936245587).
  - Open: with natural scrolling off on Linux the knob goes against the fingers (a client is not told the setting); not tried on a real trackpad; not landed.
- 2026-12-31T09:13Z checked: In the panel that opens at the right end of the menu bar, a swipe with two fingers over the brightness or the volume slider moves its value, and the value follows the fingers.
- 2026-12-31T09:13Z checked: The panel does not scroll during such a swipe, and a swipe that began on the panel's list goes on scrolling it when it comes over a slider.
- 2026-12-31T09:15Z Read by the coordinator: a59822cb43. Two repairs before it joins the 86th build: a panel that is still gliding must not stop because a slider comes under the pointer, and after a swipe past the slider's end, turning back must move it at once.
  - Only sideways swipes move a slider; up and down go on scrolling. The owner can say otherwise after trying it on the laptop.
- 2026-12-31T09:17Z Merged kit/joint-85; both review points fixed at 3755ad7 (turning back past an end moves at once; only the momentum after a slider's own stroke is kept). Unit tests red before for the end. Hosted runs started on both processors and macOS.
- 2026-12-31T10:14Z Both review points done at d5d6a39 (listen bit now 8388608). Turning back past an end moves at once; only momentum after a control's own stroke is kept; a coasting list is not stopped by a slider (ours sends no events). Hosted: arm64 and x86_64 70 PASS 0 FAIL, unit tests and kit-core whole pass; macOS swipe tests pass; red runs fail as expected. Canvas entry rendered off screen and looked at.
- 2026-12-31T10:15Z Read whole by the coordinator and accepted for the 86th build. Two fingers sideways over the volume or brightness move it; up and down still scroll what is around. How it feels under the hand needs the laptop.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: the owner's try on the laptop.
