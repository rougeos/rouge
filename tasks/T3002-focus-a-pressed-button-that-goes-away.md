---
id: T3002
title: Focus: a pressed button that goes away hands the keyboard to the next control, and a new field's shouldAutoFocus does not get it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T06:17Z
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
