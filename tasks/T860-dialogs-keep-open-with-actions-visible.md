---
id: T860
title: Dialogs — Keep Open With actions visible with many choices
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
parent: T644
---

## Goal

At the Files minimum of 680 × 360, a Dialog with a title, description, file type, six radio choices, a checkbox and two actions clips both action labels. Nine choices hide both buttons in the T644 drawing.

Please identify or provide a supported way to constrain the choices to the remaining window height, with scrolling and keyboard focus tracking. The title and actions should remain visible. T855 reproduced this with generated choices. Check a real overlay too.

## Done when

- [x] Explain or supply the shared control behavior, including small windows, long translations and keyboard movement.
- [x] Verify six and nine choices with Cancel and Open Once visible and focus reachable.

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
- 2026-12-23T15:50Z Read the second job (20261223-151034-70e6, on e39281916). The change draws as meant: 731 of 740 pictures are the same as before pixel for pixel, and the others are the long labels, one faint pixel at the end of a one-line label in "Control sizes", and a blinking caret.
  - The new checks stopped at their first question: they asked the tree for places it leaves out (what is behind an open dialog, a checkbox's box). They ask them as drawn now.
  - Found by the measurement: Page Up and Page Down did nothing from a dialog's buttons (Home and End worked). Repaired.
  - Found in the pictures: a field that asks for the focus below a long text was out of view as the dialog opened. The renderer brings what Tab reaches into view, not what a dialog opens on. Repaired in the framework, with the renderer's own call; a check for it, and for a checkbox that is the first control.
- 2026-12-23T15:51Z Repaired and pushed (41b640796, main merged in). Types, structure and style tests pass. Two hosted jobs are running on it: the new checks three times, then on main's components, where they must fail (gh-51373952771); every picture old against new (gh-51373990802). Waiting for them.
- 2026-12-23T15:54Z The coordinator set two rules for the opening. What asks for the focus is in view; when nothing asks, the dialog opens at its first line and no control out of view holds the focus.
  - The first is in the branch. The second is more than a few lines: two ways and their cost are with the coordinator (#6920 and the answer to it). Nothing of it is written yet.
  - The two hosted jobs go on: they test the rest.
- 2026-12-23T15:56Z The coordinator chose the short way for the second rule. Written, not pushed yet (the two hosted jobs on this branch are still running).
  - A dialog with a long description and nothing that asks for the focus opens at its first line; the part that scrolls has the focus, so Space scrolls. Tab goes to the first control and brings it into view.
  - After a key it shows the shared focus ring, inside its edges: the rules allow no element but lists and menus to turn its ring off. To be judged in a picture.
  - Not covered, and said in the component's docs: a long text of the app's own among the children.
  - Types, structure and style tests pass. The new check has not run.
- 2026-12-23T16:05Z Read the hosted job gh-51373952771 (41b640796). The dialog's check still judges little, and the faults are the check's own.
  - It left out the panel's hairline edge, and looked for the description by a mark it does not have. Both repaired.
  - The list behind the dialog did not move on main's code either, so "Page Down moves a list behind the dialog" is NOT shown yet. The check's list had been squeezed to fit and could not scroll. It can now, and the check first shows that the key moves it with no dialog open.
  - Page Up and Page Down now scroll the dialog from its buttons, measured.
  - The parts dialogs, focus-dismiss and main pass: 145, none failed.
- 2026-12-23T16:08Z Pictures, hosted job gh-51373990802, 41b640796 against main's components: 735 of 744 are the same pixel for pixel, every dialog that fits among them. The nine others are the long labels (T870), one faint pixel at the end of a one-line label in "Control sizes", and a blinking caret.
  - Pushed 0f87a0d9b: the opening rule and the repaired check. The hosted job gh-51377483246 runs on it: the check in parts and whole, the same with the buttons passing no key on, and on main's components. Waiting for it.
- 2026-12-23T16:19Z Read the hosted job gh-51377483246 (0f87a0d9b). The opening rules, the fits, the bar, the fades and the low window pass three times over; main's components fail the low window and the field at the opening.
  - Corrected: Page Down does NOT move a list behind an open dialog on main's code. It moves it 115 points with no dialog, 0 with one. The claim came from an older copy of the renderer's source.
  - The paging keys, Home and End reach the scrolling part by themselves. Only Up and Down need the handler, so it is cut to those (dccadefc3).
  - The key walks through the choices failed for the check's own reason: where Tab enters a radio group. Rewritten; it runs in gh-51380003157.
  - The focus ring on the scrolling part, after a key, is a question to the coordinator. It is kept unless they say otherwise.
- 2026-12-23T16:22Z The coordinator keeps the focus ring on the scrolling part. For the owner to judge in the round where they see dialogs: a dialog opened with a key, whose long description leaves no room for its first control.
  - With the ring, after a key: build/t298/t860/agree-keyed-light.png and agree-keyed-dark.png.
  - Without it, after a click: build/t298/t860/agree-light.png.
- 2026-12-23T16:34Z Everything of the check passes in the hosted job gh-51380003157 (dccadefc3, arm64): 31 of 31 with T870's, three times over.
  - Six and nine choices and long German words at 680 x 360: every choice, the checkbox and both buttons are reached by Tab, Shift+Tab and the arrows, each wholly in view.
  - With the buttons passing no key on, only the text dialog's keys fail: Up and Down need it.
  - On main's components, the low window fails in all three, and so do the key walks through nine choices and the German ones. Six choices there miss the window by 2.5 points at each end, so the walk through them passes.
  - main is merged in (8113aa737), with a newer renderer. The one hosted run for this and T870 is started on it, both architectures and macOS. Waiting for it.
  - Found beside it: Tab enters a radio group at the first option, not the chosen one. It is T915.
- 2026-12-23T16:54Z The hosted run 51383190700 (8113aa737) found one fault of mine, in a preview and not in the dialog: the canvas page "Dialog: a low window" was smaller than the window it shows with the space around it.
  - Its page is larger now (6e345e82e, with tonight's main merged in). Not pushed yet: the run's behaviour jobs are still going, and are let end.
  - macOS, the conformance tests and the debug check of that run passed. Because of the fault, the run skips x86_64.
  - Next: push, prove the page in a hosted job, and give the coordinator the head for the joint tree.
- 2026-12-23T17:02Z The run 51383190700 (8113aa737) has ended: all four behaviour jobs, conformance, macOS and the debug check pass. Its one fault is the canvas page's size, repaired in 6e345e82e, which is pushed with tonight's main merged in.
  - The repaired page is being checked in the hosted job gh-51388142952.
  - x86_64 has not run on this branch: the coordinator's joint run is its first.
- 2026-12-23T17:17Z In the coordinator's tree A (6e345e82e). The repaired page passes, and so do the parts main, menus, desktop, tables, prototypes, dialogs, focus-at-start and assistive on the merged tree with T915 on top (hosted job gh-51388142952, arm64: 566 pass, none fails).
  - Two results are unjudged there, since they need our compositor.
  - x86_64 is still to come, in the coordinator's joint run.
- 2026-12-23T17:17Z checked: Explain or supply the shared control behavior, including small windows, long translations and keyboard movement.
- 2026-12-23T17:17Z checked: Verify six and nine choices with Cancel and Open Once visible and focus reachable.
- 2026-12-23T18:08Z done

## Result

On main in 91f0ea560. A dialog fits a low window: its list scrolls and its buttons stay in sight.
