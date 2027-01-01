---
id: T3002
title: Focus: a pressed button that goes away hands the keyboard to the next control, and a new field's shouldAutoFocus does not get it
status: in-progress
owner: t3002-page-focus
area: kit
created: 2027-01-01
updated: 2027-01-01T08:49Z
parent: T2999
---

## Goal

When a page is replaced by the next one, its first field gets the keyboard by shouldAutoFocus alone.

Seen in Setup (T2999) with real keys, under sway and under our compositor. The pressed Continue goes away with its page, or comes back disabled. The keyboard moves on to the next control in the window, a button of the bar. The new page's field asks for it and is refused, since something has it.

Read in host.rs and not tried on its own: the old and the new button have the same testID, so the focused control does not count as removed. T2486 says a control that the same change removes counts as no focus.

The smallest example, not built either: a focused Button with testID go is replaced in one change by a TextInput with shouldAutoFocus and a disabled Button with testID go, and another button follows them.

Setup goes round it with native.focusFirst for each new panel. That also takes the keyboard inside the canvas, where shouldAutoFocus would not.

## Done when

- [ ] The example is a check that fails today, with the same testID and with another one, and the field gets the keyboard after the repair.
- [ ] What focusFirst does inside ignoresAutoFocus is decided and written down.

## Log

- 2027-01-01T07:57Z started: t3002-page-focus: building the example as a check first, on kit/t3002-page-focus
- 2027-01-01T08:02Z t3002-page-focus: the example is a check now (focus-at-start, page-same/other/gone/off, 3a28233ecc). On today's code it fails with the same testID on both processors, sway and our compositor: the focus lands on the next button (runs 53110023159, 53110028221). With another testID, or no new button, it passes already: only the same testID is broken. Cause: the removed button is matched by its key, which the new button has too. Repair: judge by the node.
- 2027-01-01T08:06Z t3002-page-focus: repaired on kit/t3002-page-focus (3baa1c4067): a focused control that a change removes counts as no focus by its node, also when a new element has its testID. focusFirst inside ignoresAutoFocus stays as it is (it takes the focus: the app asks); written in protocol.md and its doc comment. Hosted runs 53110510040 and 53110521195 running.
- 2027-01-01T08:15Z t3002-page-focus: focus-at-start passes on both processors under sway (hosted runs 53110510040, 53110521195). The same runs show that the second half of the repair is needed: without it the new switched-off Continue button kept the keyboard's place and Tab went from the field to it. Our compositor was not built there (UNJUDGED); the kit run 53111438615 (81326d701d, arm64, x86_64, macOS) is running.
- 2027-01-01T08:49Z t3002-page-focus: kit run 53111438615 (81326d701d): macOS 14 and 27 green, arm64 green but behaviour-7: password-call.ends, which fails the same on main's run 53109324273. So its x86_64 jobs did not start. Hosted focus, dialog and keyboard parts on arm64 (53112630604): all pass but that same line, focus-at-start under sway and our compositor. The same on x86_64 is running (53115343747).
