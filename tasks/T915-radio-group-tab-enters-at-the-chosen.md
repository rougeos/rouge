---
id: T915
title: Radio group: Tab enters at the chosen option, not at the first
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:43Z
---

## Goal

In a radio group, Tab should come back to the option that is chosen. It comes back to the first one, chosen or not.

Our own docs say what it should do. `kit/docs/protocol.md`, `focus_group`: "Tab enters at the selected one and leaves the group." The same words are on `focusGroup` in `packages/react/src/elements.ts`.

Measured with real keys on Linux, in a dialog with nine options (job gh-51380003157), the same with main's components and with T860's:

- After two presses of Down, the focus and the choice are both on the third option.
- After Tab all the way round the dialog, the focus is on the first option. The third is still the one chosen.

So a person who comes back with Tab does not land on their choice, and the next arrow key moves the choice from the first option.

Cause, read in an older copy of the renderer's source and not proved: the renderer enters a group at the member marked as selected, and our backend never gives a radio that mark. Marking the chosen one looks like a one-line change, with a risk: in a group where the choice follows the focus, the renderer also moves the focus to the marked member. An arrow key moves the focus at once and the app answers a little later, so a quick second press could be pulled back to the old option.

SegmentedControl is built the same way and was not measured.

## Done when

- [ ] Tab and Shift+Tab enter a radio group at the chosen option, and at the first one when none is chosen.
- [ ] SegmentedControl is measured, and does the same.
- [ ] Arrow keys pressed quickly, and held, lose no step while the app is slow to answer.
- [ ] A check with real keys holds it, and fails on the code before the change.

## Log

- 2026-12-23T16:35Z started
- 2026-12-23T16:35Z On a branch of its own, kit/t915-radio-tab, from main.
  - The check comes first (the coordinator): a quick second arrow press while the app is still answering lands on the option after the one pressed.
- 2026-12-23T16:43Z Built: 29f8498f4 on kit/t915-radio-tab. Not proved yet; a hosted job is on it (gh-51385072108, about 15 minutes).
  - The group names its chosen member as the place where Tab enters. The renderer has a setting for exactly this, which moves nothing else.
  - The renderer's own mark for a selected member is not used. By its source at our pin, it moves the focus back to the marked option until the app has answered, in a group whose choice follows the focus.
  - The check (part radio-tab): Tab and Shift+Tab through five groups; a choice the app changed by itself; three quick arrow keys and a held one, with an app that takes half a second to accept.
  - The job also runs the check with the renderer's mark in place, and on the code before the change. Both should fail.
