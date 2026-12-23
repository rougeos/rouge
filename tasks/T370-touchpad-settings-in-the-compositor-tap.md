---
id: T370
title: Touchpad settings in the compositor: tap to click and the like, changeable on a running session
status: done
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T09:08Z
---

## Goal

Relayed by the Mac hardware's coordinator on 2026-12-22 as the owner's words while using our desktop on a laptop (a message between agents, not said to this coordinator directly):

"Also, we'll need an option to support tap-to-click."

The compositor configures each touchpad through the input library: tap to click, tap and drag, the scroll direction, the click method, disabling the pad while typing. Today it sets none of them, so each is at the library's default.

This task: the compositor applies a small set of touchpad settings to every touchpad, at start and to one plugged in later, and they can be changed on a running session with one command (as the display scale can). Where a person changes them (the Settings app) and where they are stored per user come later; until then they are the session's start values.

Part of T271 (D200: the compositor owns trackpad feel).

## Done when

- [x] Tap to click, tap and drag, natural scrolling and disable-while-typing are applied to every touchpad at start and at hot-plug; the defaults are written down with their reasons and are the owner's to change
- [x] Each can be changed on a running session by one command, and read back; a check with a virtual touchpad or, where the headless backend has no device, a unit check of the mapping from setting to the library's call
- [x] Tried on the hardware through the Mac coordinator; landed on main

## Log

- 2026-12-22T00:38Z started
- 2026-12-22T00:42Z Built on branch kit/t370-touchpad-settings (on top of T369's branch, which holds the same control socket's scroll commands), commit 77fb7016, not pushed yet:
  - touchpad.rs: the four settings, applied through the input library to every touchpad (a device it can tap on) at start and at hot-plug; tap and drag is off whenever tap to click is.
  - The control socket's touchpad (read back, with what each setting did on each touchpad) and set_touchpad (any of the four, or default).
  - Checked on a build machine: 5 unit checks of the mapping from settings to the library's calls (against a stand-in device), clippy clean, the headless check's touchpad step passes.
  - Proposed defaults, the owner's to settle: tap to click on (the owner asked for it; the library has it off); tap and drag, natural scrolling and disable while typing on, as our choice for every touchpad.
- 2026-12-22T01:39Z Merged the scroll branch's head (debf9f44, which brings main) into kit/t370-touchpad-settings: 062e9166, local, not pushed (it would meet the same check split fault as the scroll branch until that is fixed on main). Build, 41 unit tests, clippy and the headless touchpad and scrolling steps pass on a build machine.
- 2026-12-22T02:07Z The agent's design, agreed by the coordinator: four values held in the compositor (tap to click, tap and drag, natural scrolling, disable while typing), applied through the input library's own settings to every touchpad at start and when one is plugged in, read and set on a running session over the control socket (touchpad, set_touchpad). Proposed defaults: all four on; tap to click on is what the owner asked for (relayed by the Mac coordinator). Nothing is stored yet: a place to change and keep them comes with Settings (T372). Built locally; it merges main and takes one compositor run next.
- 2026-12-22T02:10Z Pushed kit/t370-touchpad-settings at 6362a7de (main merged in; one push).
  - A touchpad added, at start or plugged in later, gets the values in force at that moment, not the start values: the touchpads and the values are kept together, and a unit check proves it with a stand-in device (changed values reach the pad there, a pad added after gets them, a removed pad no longer does).
  - The defaults are our choice for every touchpad, with their reasons beside them in the code: tap to click (asked for by the owner), tap and drag with it, natural scrolling (our apps' scrolling is designed for it), disable while typing (a palm on the pad).
  - The README says the values are forgotten when the session ends until the Settings app keeps them (T372).
  - Build machine: 42 unit tests, clippy clean, headless scrolling and touchpad steps pass on both renderers. Desktop run 50951258191.
- 2026-12-22T02:10Z Pushed once (6362a7de on kit/t370-touchpad-settings, main merged). The coordinator's three conditions are met: the defaults are written as our choice for every touchpad, with their reasons beside them; a touchpad plugged in later gets the values in force at that moment (a unit check with the stand-in device); the README says the values are forgotten at the session's end and that keeping them comes with Settings (T372). One earlier line of this log was reworded by the coordinator to say the same (the defaults are ours for every touchpad). The compositor run is in progress; the kit run ended at once, since nothing under kit changed (T375 at work).
- 2026-12-22T02:19Z Desktop run 50951258191 on 6362a7de: green on all four parts. Ready for the coordinator to land; the trial on the hardware is still to do.
- 2026-12-22T02:31Z Main merged again (with the cursor work): head 2f2b23d6, desktop run 50953337940 green on all four parts. Ready to land; the trial on the hardware is still to do.
- 2026-12-22T02:31Z On main (439a132f, from 2f2b23d6). Read by the coordinator: the four-part compositor run on that head, merged with cursor recognition, green on every part. Not yet on any image: the pin now building is the scroll fix's; the next pin holds this. The owner tries tap to click on the laptop then.
- 2026-12-22T02:31Z checked: Tap to click, tap and drag, natural scrolling and disable-while-typing are applied to every touchpad at start and at hot-plug; the defaults are written down with their reasons and are the owner's to change
- 2026-12-22T02:31Z checked: Each can be changed on a running session by one command, and read back; a check with a virtual touchpad or, where the headless backend has no device, a unit check of the mapping from setting to the library's call
- 2026-12-22T02:31Z blocked: the coordinator: the work is on main; what is left is the trial on the laptop through the Mac coordinator, with an image whose pin holds it (the pin after the one now building)
- 2026-12-22T07:42Z assigned: resume agent
- 2026-12-22T07:42Z Relayed by the Mac hardware's coordinator on 2026-12-21 as the owner's words while using the laptop (a message between agents, not said to this coordinator directly): the owner noticed a delay between a tap on the trackpad and the click, and with tap-and-drag switched off on the running session said 'Yeah that's much better.'
  - Cause: with tap-and-drag on, every single tap waits for a possible second touch before the click is sent. macOS ships with dragging by tap off.
  - The coordinator's change: the default becomes tap to click on, tap-and-drag off. Tap-and-drag stays a setting, for Trackpad in Settings (T372). Given to the resume agent as a small change on its own branch.
- 2026-12-22T07:46Z Resume agent: on kit/t370-tap-drag-off from main, the default becomes tap and drag off. Tap to click, natural scrolling and disable while typing stay on, and tap and drag stays a setting set_touchpad can turn on. The timing is untouched.
  - touchpad.rs: Settings::DEFAULT, with the reason beside it, and a new unit test of the default (a tap clicks, tap and drag told off, the rest on). The other unit tests no longer assume all four on.
  - README and the touchpad proposal's table say the new default.
  - The headless check's touchpad step expects it, and also sets tap and drag on and back off.
- 2026-12-22T07:57Z Resume agent: desktop run 51003536045 on 43cfc6fe is red, but not from this change. Main's flaky feed test failed in part 1: feed.rs:556, left Done, right Drop, the fault T446 fixes, not yet on main.
  - T370's own checks pass. The seven touchpad unit tests are ok, the new default test among them.
  - The headless touchpad step passes on both renderers (parts 2 and 4), with the new default read back.
  - Parts 2, 3 and 4: 'PASS: 0 failed'.
  - Not run: part 1's clippy and headless steps, stopped by the unit test failure.
  - Next: merge main once T446 is on it, then one run on that head.
- 2026-12-22T08:11Z Resume agent: main merged (d3e610a5, with T446). Desktop run 51005926072 on that exact head is green, read line by line.
  - Unit tests: 72 passed, among them the new default test.
  - Clippy: clean.
  - Headless check: parts 1 to 4 each 'PASS: 0 failed'; no FAIL or UNJUDGED line.
  - The touchpad step reads back the new default on both renderers.
  - Ready for the coordinator. The trial on the laptop is the Mac coordinator's.
- 2026-12-22T08:12Z On main as c1a10f11 (2026-12-22), landed by the coordinator from kit/t370-tap-drag-off d3e610a5 on desktop run 51005926072, read: 72 unit tests passed with the_default_taps_to_click_without_tap_and_drag among them; parts 1 and 2 'PASS: 0 failed' with no FAIL or UNJUDGED line.
  - Not verified: a tap on real hardware with the default. The Mac coordinator has the commit for its compositor swap on the laptop; the task closes on the owner's word.
- 2026-12-22T08:57Z Live on the laptop (Mac coordinator, 2026-12-22T08:55Z): the trial compositor from main at 152a5462 applies tap to click on and tap and drag off out of the box, at start and when the touchpad comes back after a console switch. The owner's trial is what is left.
- 2026-12-22T09:08Z checked: Tried on the hardware through the Mac coordinator; landed on main
- 2026-12-22T09:08Z The owner, 2026-12-22, on the laptop (relayed by the Mac coordinator): 'Tap to click works.' With tap and drag off by default, out of the box, on the compositor built from main at 152a5462.
- 2026-12-22T09:08Z done

## Result

Tap to click is on and tap and drag is off by default on every touchpad, each changeable on a running session. The owner tried it on the laptop: 'Tap to click works.'
