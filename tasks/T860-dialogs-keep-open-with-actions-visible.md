---
id: T860
title: Dialogs — Keep Open With actions visible with many choices
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:10Z
parent: T644
---

## Goal

At the Files minimum of 680 × 360, a Dialog with a title, description, file type, six radio choices, a checkbox and two actions clips both action labels. Nine choices hide both buttons in the T644 drawing.

Please identify or provide a supported way to constrain the choices to the remaining window height, with scrolling and keyboard focus tracking. The title and actions should remain visible. T855 reproduced this with generated choices. Check a real overlay too.

## Done when

- [ ] Explain or supply the shared control behavior, including small windows, long translations and keyboard movement.
- [ ] Verify six and nine choices with Cancel and Open Once visible and focus reachable.

## Log

- 2026-12-23T14:26Z assigned: t298-bar-pictures
- 2026-12-23T14:26Z The coordinator's design. True, and it is the library's fault: Dialog has no height limit, so its buttons leave a low window.
  - The title and the buttons always stay in view. What is between them (the description and the children) scrolls when the panel would be taller than the window less 16 pt above and below; when it fits, nothing changes, not by one pixel.
  - A focused control inside comes into view by itself; our scroll bar and its fade show that there is more. No new prop for apps.
  - Six and nine choices, long German words, a 680 x 360 window; arrows, Tab and Shift+Tab reach every choice and both buttons.
- 2026-12-23T14:50Z started: Read; T870 goes on the same branch, with one hosted run for both.
- 2026-12-23T14:57Z Built as the coordinator designed it: a2bf9ff41 on kit/t860-dialog-height, one branch with T870. Not proved yet.
  - What is between the title and the buttons is a scroll area as wide as the panel, so that it cuts no focus ring. The fade has no length at rest at an end: the usual one keeps 4 points there, which would have changed a dialog that fits.
  - No use of T779's calls so far. Whether Tab, the arrows and a field that asks for the focus come into view by themselves is what the new check measures.
  - A batch runs on the build machine (20261223-145657-c504): the new check dialog-height with six, nine and nine long German choices at 680 x 360, real keys, the same check on the old code, and every canvas picture old against new.
- 2026-12-23T15:00Z Waiting for the build machine: place 7 of 15 in line at 15:05Z.
  - A dialog that is only a long text (asked in #6518): read in the renderer, not measured. Arrows and Space do not scroll it while the focus is on a button, and Page Down may scroll a list behind the dialog.
  - Proposed to the coordinator: while the focus is on the buttons, the arrows, Page keys, Home and End scroll the dialog's middle; Space goes on pressing the button. Not built before their answer.
- 2026-12-23T15:06Z The coordinator agrees (#6579): while the focus is on the buttons, the arrows, Page keys, Home and End scroll the dialog's middle and nothing behind it; Space presses the button. Building it.
  - The first batch has started on the build machine. (Its place in line was read at 15:00Z, not 15:05Z as logged above.)
- 2026-12-23T15:08Z The first batch (20261223-145657-c504) tested none of the new checks: the check's own app did not build, for one class the framework does not have (content-start). My mistake: the type check does not see classes, and I had not built the app before queueing. Fixed; every app of these checks now builds.
  - Its other half goes on: every canvas picture, old against new. The keys, Switch and the checks go in a second batch as soon as it ends.
- 2026-12-23T15:10Z The same comparison has no difference in any picture of a dialog that fits.
  - The keys are in e39281916 with their checks. The second batch is queued (20261223-151034-70e6): the new checks, Switch, the keys on main's code and on this, the real window's pictures, and old against new again.
