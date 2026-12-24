---
id: T915
title: Radio group: Tab enters at the chosen option, not at the first
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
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

- [x] Tab and Shift+Tab enter a radio group at the chosen option, and at the first one when none is chosen.
- [x] SegmentedControl is measured, and does the same.
- [x] Arrow keys pressed quickly, and held, lose no step while the app is slow to answer.
- [x] A check with real keys holds it, and fails on the code before the change.

## Log

- 2026-12-23T16:35Z started
- 2026-12-23T16:35Z On a branch of its own, kit/t915-radio-tab, from main.
  - The check comes first (the coordinator): a quick second arrow press while the app is still answering lands on the option after the one pressed.
- 2026-12-23T16:43Z Built: 29f8498f4 on kit/t915-radio-tab. Not proved yet; a hosted job is on it (gh-51385072108, about 15 minutes).
  - The group names its chosen member as the place where Tab enters. The renderer has a setting for exactly this, which moves nothing else.
  - The renderer's own mark for a selected member is not used. By its source at our pin, it moves the focus back to the marked option until the app has answered, in a group whose choice follows the focus.
  - The check (part radio-tab): Tab and Shift+Tab through five groups; a choice the app changed by itself; three quick arrow keys and a held one, with an app that takes half a second to accept.
  - The job also runs the check with the renderer's mark in place, and on the code before the change. Both should fail.
- 2026-12-23T16:58Z Proved on arm64 for the groups themselves (hosted job gh-51385072108, 29f8498f4): the check's 6 results pass, three times over.
  - On the code before the change, the 4 about where Tab enters fail. SegmentedControl had the fault too, and is mended with it.
  - With the renderer's own mark in place of ours, Tab is right but keys are lost: three quick presses of Down asked the app for the same option three times, and a held key went back and forth between two. So that way is ruled out.
  - Not run in that job: the other checks that use Tab. I named a part that does not exist.
  - A second job (gh-51388142952, 772189827, with T860 and T870 merged in) runs those. It also measures a dialog whose chosen option is below the fold, because T860's rule says that nothing out of view may hold the focus.
- 2026-12-23T17:17Z The second job (gh-51388142952) passes: 37 of 37 of our parts, and 566 of the other parts, none failing. But its measurement found that the change breaks T860's rule.
  - A dialog's opening focus goes to the chosen option too now. With the last of nine chosen in a window 360 points high, that is 69 points below what is in view.
  - Mended in 2f84b519d. A dialog now asks where its focus is once it is open, and leaves any control that is out of view until Tab. Before, it judged by its description's length only.
  - This also covers a long text of the app's own among a dialog's children, which T860 left to the app.
  - It needed one new question to the renderer's side, `native.focusPlace(node)`: where the focus is, and how much of it is in view.
  - Two new cases hold it. The job gh-51392307117 runs them on this change, and on the dialog as T860 has it, where they should fail.
- 2026-12-23T17:27Z checked: Tab and Shift+Tab enter a radio group at the chosen option, and at the first one when none is chosen.
- 2026-12-23T17:27Z checked: SegmentedControl is measured, and does the same.
- 2026-12-23T17:27Z checked: Arrow keys pressed quickly, and held, lose no step while the app is slow to answer.
- 2026-12-23T17:27Z checked: A check with real keys holds it, and fails on the code before the change.
- 2026-12-23T17:27Z Proved on arm64 at 2f84b519d (hosted job gh-51392307117): 39 of 39 results of our three parts, three times over. The parts dialogs and scroll-into-view and the core's own tests pass too.
  - With the last of nine chosen, out of view, the dialog opens at its first line. Tab then brings that option into view with the focus, still the chosen one.
  - With the third chosen, in view, the focus is on it from the opening.
  - On the dialog as T860 has it, exactly the two new cases fail. One of them does not need T915 at all: below a long text of the app's own, the focus opened 540 points out of view. T860 had written that down as left to the app.
  - The larger parts (main, menus, desktop, tables, prototypes) passed on the commit before this one and were not run again. x86_64 and macOS have not run.
  - Ready for the coordinator's next tree, after T860.
- 2026-12-23T18:31Z done

## Result

On main (7aafd8d91): Tab enters a group of options at the chosen one. Read in run 51398035679 on arm64 and macOS.
