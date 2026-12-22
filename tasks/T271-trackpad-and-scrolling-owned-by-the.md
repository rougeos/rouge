---
id: T271
title: Trackpad and scrolling owned by the compositor: one feel for every app
status: done
owner: kit coordinator
area: kit
created: 2026-12-21
updated: 2026-12-22T13:11Z
preview: page The design
---

## Goal

Relayed by the coordinator of Apple Silicon support on 2026-12-21 as the owner's direction (a message between agents; not yet confirmed by the owner to this coordinator): the trackpad and scrolling must feel as good as macOS or better, and no individual app decides it.

Today on Linux the input library stops at finger lift and each toolkit (GTK, Qt, Firefox, Chromium and Electron) applies its own scroll speed and its own glide.

Proposed split:

the compositor owns the touchpad

and gesture pipeline (pointer acceleration, scroll distance from physical millimeters, the glide after the fingers lift with an instant stop at the next touch, multi-finger gestures, palm and thumb rejection from contact shape and pressure, the click-strength setting),

so that our apps and every other toolkit scroll the same.

The Apple Silicon kernel already gives full-rate multi-touch contacts with physical resolution for built-in and wireless trackpads.

## Choice

The touchpad design is written (Open Page; it is desktop/compositor/docs/proposals/touchpad.md). It recommends your lean: our own library from raw contacts, built in stages.

What it found:

- the stock input library never gives the contacts, so palm rules, tap timing, gesture thresholds, click strength and a stop exactly at the touch are out of reach with it
- inside a session a touchpad is the stock library's or ours, whole; so our reading of contacts comes at stage 5, with a switch back per device
- what you feel first comes earlier: stage 3, one glide in every app of every toolkit, stopped at a touch, still on the stock library's events

The stages: 1 a recorder, replay and a probe app to measure against macOS; 2 an experiment on real GTK, Qt, Chromium and Firefox windows; 3 one glide for every app; 4 our apps' protocol; 5 our library takes one touchpad; 6 gestures; 7 click strength; 8 parity.

Its leans, yours to change:

- the ChromeOS gestures library is read for ideas, never linked or copied (it is BSD-3-Clause)
- other apps get the compositor's glide if the experiment holds; a toolkit where it fails keeps its own
- in our apps the compositor decides whether a lift glides and when it stops, and the framework draws it, as on macOS
- scroll distance still differs between other toolkits (1 to 12 times); accepted for apps we do not ship
- tap to click is off by default, as on macOS, with a switch
- reduced motion leaves the glide on, with its own switch
- one set of touchpad settings for all touchpads

One more for you: curves we measure on macOS through its public interfaces would be recorded as numbers in this public repository, as our scroll recordings already are. Say if they should stay private instead.

The riskiest part is the glide for other toolkits: it holds back the protocol's stop until the glide ends. Stage 2 tries it before anything is built on it.

1. Go as recommended: start stages 1 and 2 now
2. Go, with changes to the leans (say which)
3. Not this shape (say what)

Lean: 1

## Answer

- 2026-12-22T13:08Z option 2: Go, with changes to the leans (say which); Go with all the stages. Also: we need solutions for the scroll distance differing per toolkit. Also: Tap to click on by default.

## Done when

- [x] The owner confirms the direction and where it sits in the plan
- [x] A design with options: the stock input library with our own glide on top, the ChromeOS gesture library, or our own pipeline from raw contacts;
  - and how other toolkits are kept from adding their own glide
- [ ] Measured against macOS on the same trackpad before any claim of parity

## Log

- 2026-12-21T02:00Z asked: The coordinator of Apple Silicon support relayed this as your direction:
  - trackpad feel and scrolling at macOS level or better, owned entirely by the compositor (pointer acceleration, scroll distance, the glide after the fingers lift, gestures, palm rejection), with no app or toolkit deciding any of it.
  - I have written it down as this task and not started it. Is that your direction, and when should it start?
  - Today the compositor has keyboard and pointer only, through the stock input library; window frames, fullscreen and the painter are in work.
  - Our own apps already do their own scrolling and glide in the framework, so the new part is doing it for every other toolkit, which means a touchpad pipeline of our own in the compositor:
  - a design with options first (stock library plus our glide, the ChromeOS gesture library, or our own from raw contacts).
  - (1: Yes, and start the design now, beside the current work; 2: Yes, but after window frames and the desktop's first pieces are on the image; 3: Not as described: I will say what I want)
- 2026-12-21T02:03Z answered: option 2 (Yes, but after window frames and the desktop's first pieces are on the image); And we'll probably go for our own lib for max control.
  - But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion.
- 2026-12-21T02:04Z The owner's answer is recorded as D200: the direction is confirmed (the compositor owns trackpad feel and scrolling for every app, at the level of macOS or better) and placed after window frames and the desktop's first pieces on the image;
  - a library of our own is the owner's lean ('probably'), and what is learned from the ChromeOS gesture library and from macOS's timings is learned clean-room. In the plan under Waiting.
  - Not started.
- 2026-12-21T02:04Z checked: The owner confirms the direction and where it sits in the plan
- 2026-12-21T03:50Z For when this starts: the Apple Silicon coordinator has captured the trackpad's input capabilities on real hardware (the SPI trackpad with Force Click) and the driver's twenty Force Touch and haptic settings, anonymized, in its handoff note trackpad-evdev-m1.md (its own checkout's handoff folder);
  - ask it for the file.
- 2026-12-21T23:58Z Its first stage is started as T369 (2026-12-21), on the first run on real hardware: scrolling was felt as far too sensitive there. The stage is the mapping from a finger's travel to scroll distance in the compositor, measured first.
- 2026-12-22T00:02Z A second stage is written down as T370 (2026-12-22): the touchpad's settings (tap to click first, asked for by the owner on the hardware), applied by the compositor and changeable on a running session.
- 2026-12-22T00:16Z Owner, 2026-12-22, asked: 'Are we still using libinput? I thought we might bypass it. Or is it that we interpret its events, and then fake the events we send to apps?'
  - Answered by the coordinator: today the input library's events are passed on unchanged; T369 and T370 put the compositor between them and the apps (the second model); reading raw contacts ourselves is one of this task's three options, not chosen.
  - The condition the owner set for the design (window frames and the first pieces on the image) is met. The three options go to the owner as a choice once T369's measurements on the hardware are in, with the coordinator's lean: keep the library for reading devices, own everything above it, and read raw contacts only for touchpads and only if a measurement shows the feel cannot be reached otherwise.
- 2026-12-22T00:20Z Correction by the coordinator to the entry above: the lean written there ('keep the library') is not the owner's direction and is withdrawn.
  - The owner's answer on this task stands: 'we'll probably go for our own lib for max control. But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion.'
  - So T369 and T370 are the interim: the stock input library, with the compositor mapping what it reports before apps see it. This task is the pipeline of our own, from raw contacts.
  - Clean room, as the coordinator applies it: values come from behavior observed from outside (what an app receives for a measured stroke), never from another system's own tables or code.
- 2026-12-22T00:22Z started
- 2026-12-22T00:22Z Started 2026-12-22: the owner's condition (window frames and the first pieces on the image) is met since the first run on hardware, and the owner asked tonight whether the input library is still in the path.
  - The design is written by its own agent, on branch kit/t271-touchpad-design, as desktop/compositor/docs/proposals/touchpad.md. No code in this stage.
  - T369 and T370 stay the interim on the stock library, with the trackpad agent.
- 2026-12-22T00:27Z Design agent started (t271-touchpad): branch kit/t271-touchpad-design, document desktop/compositor/docs/proposals/touchpad.md.
  - Reading the interim (T369's branch), the framework's scrolling page and D200; research started on the toolkits' scroll handling, the ChromeOS gestures library and the stock input library's limits.
- 2026-12-22T00:29Z Outline sent to the coordinator and agreed, with seven remarks folded in: an experiment stage for withholding the stop from other toolkits, the protocol for our apps kept out of what a developer writes, the hybrid first stage's edges (who drops what, VT switch, sleep, hot-plug), the shared plain-math crate, the settings people look for by name, a latency budget, and the same clean-room measurement for pointer acceleration.
  - The device facts the design needs were asked of the Mac coordinator privately; the design states them generically.
- 2026-12-22T00:43Z The design is written: desktop/compositor/docs/proposals/touchpad.md, commit da2f98ab on kit/t271-touchpad-design (signed, pushed; Markdown only).
  - Recommendation: our own library from raw contacts (option c), in eight stages; the first four (recorder and probe, a toolkit experiment, one glide for every app on the stock library's events, our apps' protocol) do not depend on the choice.
  - Found while writing: inside the session a touchpad is the stock library's or ours, whole (the session hands out each device once, and a copy of the descriptor shares one queue), so the hybrid first stage was dropped; the coordinator agreed.
  - Found in the toolkits' source: GTK, Chromium and Firefox start their own glide at the stop, Qt does not; and a protocol point scrolls 1 to 12 points depending on the toolkit. Nothing was tried on a running system: stage 2 is that experiment.
  - Eight questions for the owner are in section 13, each with options and a lean. Left for the coordinator to review and to put to the owner.
- 2026-12-22T00:44Z preview: page The design
- 2026-12-22T00:44Z asked: The touchpad design is written (Open Page; it is desktop/compositor/docs/proposals/touchpad.md). It recommends your lean: our own library from raw contacts, built in stages. What it found: - the stock input library never gives the contacts, so palm rules, tap timing, gesture thresholds, click strength and a stop exactly at the touch are out of reach with it - inside a session a touchpad is the stock library's or ours, whole; so our reading of contacts comes at stage 5, with a switch back per device - what you feel first comes earlier: stage 3, one glide in every app of every toolkit, stopped at a touch, still on the stock library's events The stages: 1 a recorder, replay and a probe app to measure against macOS; 2 an experiment on real GTK, Qt, Chromium and Firefox windows; 3 one glide for every app; 4 our apps' protocol; 5 our library takes one touchpad; 6 gestures; 7 click strength; 8 parity. Its leans, yours to change: - the ChromeOS gestures library is read for ideas, never linked or copied (it is BSD-3-Clause) - other apps get the compositor's glide if the experiment holds; a toolkit where it fails keeps its own - in our apps the compositor decides whether a lift glides and when it stops, and the framework draws it, as on macOS - scroll distance still differs between other toolkits (1 to 12 times); accepted for apps we do not ship - tap to click is off by default, as on macOS, with a switch - reduced motion leaves the glide on, with its own switch - one set of touchpad settings for all touchpads One more for you: curves we measure on macOS through its public interfaces would be recorded as numbers in this public repository, as our scroll recordings already are. Say if they should stay private instead. The riskiest part is the glide for other toolkits: it holds back the protocol's stop until the glide ends. Stage 2 tries it before anything is built on it. (1: Go as recommended: start stages 1 and 2 now; 2: Go, with changes to the leans (say which); 3: Not this shape (say what))
- 2026-12-22T00:44Z The design is on main (landed from kit/t271-touchpad-design at da2f98ab, Markdown only). The coordinator read its summary, comparison, stages, the section on other toolkits' glide, the measurement plan, the recommendation and the questions; it holds no hardware-specific figure and reads no system's own tables. Its recommendation and leans are put to the owner as one choice.
- 2026-12-22T02:32Z From the trackpad agent's final report on T369 and T370 (2026-12-22), what the input library cannot give us, for this design:
  - Palm rejection: decided by the library's own heuristics; the compositor never sees the contacts, so it cannot improve on them. Blocked.
  - The start of a scroll and two-finger detection: fixed inside the library, not configurable; the first 1.3 to 1.8 mm of a stroke gives nothing. Blocked.
  - Per-contact data (finger positions, pressure, gestures by finger placement): not reported for touchpads. Blocked.
  - A glide for other toolkits: the library gives none; the compositor could make one after the stop, at the risk of a double glide in toolkits that already glide. Awkward, not blocked.
  - Resting fingers to stop a glide: the library's hold gesture can serve. Awkward.
  - Speed curves: scroll is ours to shape now (T369); the pointer has the library's flat, adaptive and custom profiles. Not blocked.
- 2026-12-22T13:08Z answered: option 2 (Go, with changes to the leans (say which)); Go with all the stages. Also: we need solutions for the scroll distance differing per toolkit. Also: Tap to click on by default.
- 2026-12-22T13:10Z The owner answered, 2026-12-22T13:08Z: "Go, with changes to the leans (say which); Go with all the stages. Also: we need solutions for the scroll distance differing per toolkit. Also: Tap to click on by default."
  - What that settles, read against the design's eight questions:
  - our own library from raw contacts, in all eight stages, with the stock library kept per device as the way back;
  - the scroll distance that differs between other toolkits is not accepted as it is: solutions are owed, and they are looked for in stage 2, on real windows of each toolkit;
  - tap to click is on by default (it already is, since T370);
  - the other leans stand as written: the ChromeOS library read for ideas and never linked or copied; the compositor's glide for other apps if the experiment holds; in our apps the compositor decides the glide and the framework draws it; reduced motion leaves the glide on, with its own switch; one set of settings for all touchpads.
  - Not answered: whether curves measured on macOS through its public interfaces may be recorded as numbers in this public repository. Until the owner says, such numbers stay out of tracked files.
- 2026-12-22T13:11Z checked: A design with options: the stock input library with our own glide on top, the ChromeOS gesture library, or our own pipeline from raw contacts;
- 2026-12-22T13:11Z done

## Result

The touchpad's design is decided: our own library from raw contacts, in eight stages (D222).

The owner, 2026-12-22: "Go with all the stages. Also: we need solutions for the scroll distance differing per toolkit. Also: Tap to click on by default."

The design is desktop/compositor/docs/proposals/touchpad.md, on main. Its other leans stand. Stage 1 is T478 and stage 2 is T479; stages 3 to 8 get their tasks as each is reached.

The third item here is left unticked on purpose: measuring against macOS on the same trackpad is the work of stage 1 (the probe app) and stage 8 (parity), and no claim of parity is made before it.

Still the owner's to say: whether curves measured on macOS through its public interfaces may be recorded as numbers in this public repository. Until then they stay out of tracked files.
