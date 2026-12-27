---
id: T1592
title: Controls: a short click shows its press, and a menu flashes the item that was chosen
status: in-progress
owner: t1592-press
area: kit
created: 2026-12-26
updated: 2026-12-27T02:49Z
preview: canvas kit/t1592-press: Press feedback (compare)
---

## Goal

A click that is over quickly shows no press at all today: the pressed look is there only while the button is held.

The owner, 2026-12-26, in T508's thread: "new task for the kit coordinator: let's do a test of clickable controls where the pressed state is always shown for at least X ms on a click. Right now on short clicked, we never see it. Also, it's let's explore that in dropdowns/menus, like macOS does, with a flash of the selected item before closing the menu".

It is a test: a preview with choices comes first, and nothing changes in the library before the owner has chosen.

What is settled already and stays: nothing changes on hover; a menu opens at once, does not move before it closes, and leaves with the standard exit (T291, T760).

## Thread

- 2026-12-26T08:44Z agent, iteration 1: A page to compare a press that stays visible after a short click, and a menu that flashes the chosen item.
  - My pick, and how the page opens: a press stays 120 ms and ends at once.
  - Menus: one blink of 100 ms, then the action.
  - The action waits for the menu to leave because, run at once, a dialog opens over the menu and nothing has the keyboard focus after it closes.
  - Sidebar rows and segments show no press: they answer at once with their selection.
  - your turn: is 120 ms right? And for menus, the blink or the stronger tone?
- 2026-12-27T01:26Z owner: - I don't think it's necessary for components that already show that a click happened in other ways (switch, checkbox, sidebar item, segmented controls). Only buttons pretty much.
  - For buttons: 80ms is good. No fade.
  - For menus: One blink, 100ms, when the menu leaves.
  - Unrelated: let's have another agent work on animating segmented controls.
- 2026-12-27T01:26Z agent, state: seen
- 2026-12-27T01:26Z agent: Noted: buttons only, 80 ms, no fade; menus one blink of 100 ms, then the action.
  - The page now opens on that.
  - The segmented control's animation goes to the coordinator.

## Done when

- [ ] A canvas entry to compare, with a switch for how long a press stays visible (as today, and at least three lengths), on buttons, icon buttons, joined buttons, a switch, a checkbox, a row that opens and a card
- [ ] In the same round, the chosen item of a menu, a context menu and a select's list flashes before the menu leaves, with a switch: as today, and at least two forms of the flash
- [ ] What each choice costs is measured and written in the task: how much later the action runs and the menu is gone, in milliseconds, for the pointer and for the keyboard
- [ ] The owner has chosen, for controls and for menus
- [ ] The choice is built in the library for every control, with a check that a short click is visible and that the action is not later than chosen; a decision record; an entry in kit/docs/changes.md

## Log

- 2026-12-26T08:26Z assigned: t1592-press
- 2026-12-26T08:26Z Handed out as a design round: a preview with choices first, TypeScript only.
- 2026-12-26T08:27Z started
- 2026-12-26T08:27Z Delegated agent t1592-press began on branch kit/t1592-press: read the controls and menus; plan sent to the coordinator before code.
- 2026-12-26T08:27Z Plan approved. For the library later (not built in the design round):
  - The renderer paints an element's own press on the drawing thread: a patch in our fork with a minimum press time (release plus timer, Space and Return too).
  - group_press delays its live color reset by the same time.
  - The action stays at the release; the preview's two library hunks are trial code only.
- 2026-12-26T08:36Z Preview built on kit/t1592-press: entry Components/Button, "Press feedback (compare)".
  - Cost, controls: the action stays at the release (0 to 3 ms measured, pointer and Space); the press is drawn 80, 120 or 180 ms.
  - Cost, menus: the menu closes later by the flash (101 and 150 to 152 ms measured at 100 and 150), then its usual 0.2 s fade. The action waits too only with "when the menu leaves".
  - Checked off screen: a press and release in the same turn shows the press in every control but the segmented control and the sidebar (as they are); "as today" shows none.
  - Found: with the action at once, an item that opens a dialog leaves no focus after the dialog closes; with "when it leaves" the focus returns as today.
- 2026-12-26T08:44Z For the page's readers (taken off the page):
  - Figures: the lines beside each area give press to release, how long the pressed look is drawn, release to action and release to the menu closing. The menu's own 0.2 s fade follows.
  - Reduce Motion: the one blink stays, since nothing moves and it happens once.
  - With "Fade", the checkbox and a labelled switch's knob end at once.
- 2026-12-26T08:44Z For the final form (not built yet):
  - The press is held by the drawing thread (the renderer's shortest press; group_press waits with its reset), not by React timers.
  - T1550 and T1543 change menuList.tsx: land after them.
- 2026-12-26T08:44Z preview: canvas kit/t1592-press: Press feedback (compare)
- 2026-12-27T01:26Z Chosen by the owner, 2026-12-27 01:26Z, in the thread:
  - "I don't think it's necessary for components that already show that a click happened in other ways (switch, checkbox, sidebar item, segmented controls). Only buttons pretty much."
  - "For buttons: 80ms is good. No fade."
  - "For menus: One blink, 100ms, when the menu leaves."
  - The entry "Press feedback (compare)" on kit/t1592-press now opens on these values, with no held press on the switch and the checkbox.
- 2026-12-27T01:27Z Build handed to t1592-press by the coordinator: the renderer's shortest press first (a five-line plan before code), then the framework, the menu's blink, checks and docs.
- 2026-12-27T01:28Z Plan for the renderer's part sent to the coordinator: the element asks for a shortest pressed look; the runtime keeps node and end time, woken once by its input timers. Waiting for the answer.
- 2026-12-27T01:37Z Build: renderer commit 5f77b87f written (El::press_hold) and framework on kit/t1592-press at c1ecd0d4d (library asks for the hold; menu blink; new check part press-hold). Hosted jobs gh-52039101239 (arm64) and gh-52039118326 (x86_64) compile it with the proposed patch and run the menu and press parts.
- 2026-12-27T02:03Z Renderer commit 3f21b0cb ready for the coordinator to read (compiled; press-hold checks passed on arm64, gh-52040005067). Found and fixed: an action run after the menu's blink was no longer the press's (mayConfirm false, a focus it asked for taken back); new keepInput in @rouge-kit/react, 8e4275def. Running: arm64, x86_64 and fault jobs.
- 2026-12-27T02:27Z Clean runs on both types: every check of the chosen parts passed but press-hold.blink.may-confirm, a fault of the check itself (no <Window> in its page), fixed in c383c2bf9. Faults seen red: no hold on buttons, the choice at once, outside the press, action late, a row always drawing, a hold on the row that asked none, a cancelled press lingering, no wake. Running: the rest of the faults and x86_64 again.
- 2026-12-27T02:41Z Pin moved on kit/t1592-press to 4edb758c (pin-2026-12-26v: the shortest press and T1825's three), 4af74de99; proposed patch file dropped. Next: the fault jobs' results, then merge the thirty-sixth when the coordinator says it is on main, run my parts on it and hand in.
- 2026-12-27T02:47Z press-hold on the old pin with the patch: 19 of 19 on arm64 (gh-52044907597) and x86_64 (gh-52044922958). Every check now seen red with its fault, among them the dialog's (menu staying over it), the replaced row's (a hold read by every element) and the submenu row's. Not yet built on the new pin.
- 2026-12-27T02:49Z The coordinator accepted the build, the reused row included; its limit is now one sentence in kit/docs/component-style.md. Waiting for the thirty-sixth on main to merge and run the parts on the new pin.
