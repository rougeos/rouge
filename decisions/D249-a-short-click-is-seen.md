---
id: D249
title: A short click on a button is seen, and a menu blinks the item that was chosen
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62, D229]
specs:
  - specs/13-app-framework.md
---

# D249: A short click on a button is seen, and a menu blinks the item that was chosen

A button shows that it was pressed for at least 80 milliseconds, however short the click, and then stops at once, with no fade. A menu blinks the chosen item once, for 100 milliseconds, before it leaves, and the item's action runs as it leaves. Controls that show the click in another way, such as a switch or a checkbox, stay as they are.

**Status:** decided on 2026-12-26 by the owner, in the design round of task T1592. It is not built yet.

## Context

A button had its pressed look only while the mouse button was held. A quick click is over before a picture of it is drawn, so most clicks showed nothing at all. The owner asked for a trial: "let's do a test of clickable controls where the pressed state is always shown for at least X ms on a click. Right now on short clicked, we never see it." And for menus: "like macOS does, with a flash of the selected item before closing the menu".

## What was considered

The owner compared these in a preview, on every kind of control:

- **How long a press stays:** as before, 80, 120 or 180 milliseconds, with or without a fade at its end. The agent's advice was 120, without a fade.
- **Which controls:** all that can be clicked, or only those that show nothing else.
- **A menu's chosen item:** as before; one blink; a stronger tone. And whether the action runs at once or when the menu leaves.

## Decision and reasons

The owner's words:

- "I don't think it's necessary for components that already show that a click happened in other ways (switch, checkbox, sidebar item, segmented controls). Only buttons pretty much."
- "For buttons: 80ms is good. No fade."
- "For menus: One blink, 100ms, when the menu leaves."

The coordinator reads "buttons" as every control that shows no other answer to a click: buttons, icon buttons, joined buttons, a row or a card that opens something. Radio buttons show their choice and are left out.

There is a second reason for running a menu's action as the menu leaves. When it ran at once in the trial, a dialog opened over the menu, and after the dialog closed nothing had the keyboard.

## What it costs

- A menu is gone 100 milliseconds later than before, and its action runs that much later. A button's action is not delayed.
- The pressed look has to end by itself, so the renderer needs a small change of ours.
- With Reduce Motion on, the blink stays: it happens once and nothing travels.

## Links

- [D62](D062-design-language-first-choices.md): the first choices for the design, among them no change on hover
- [D229](D229-motion-standard.md): the standard motion
- [specs/13-app-framework.md](../specs/13-app-framework.md)
