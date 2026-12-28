---
id: T1592
title: Controls: a short click shows its press, and a menu flashes the item that was chosen
status: done
owner: t1592-press
area: kit
created: 2026-12-26
updated: 2026-12-28T03:26Z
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

- [x] A canvas entry to compare, with a switch for how long a press stays visible (as today, and at least three lengths), on what the owner named: buttons, and the menus' chosen item. Components that show a click in other ways (a switch, a checkbox, a sidebar's row, joined buttons) stay as they are
- [x] In the same round, the chosen item of a menu, a context menu and a select's list flashes before the menu leaves, with a switch: as today, and at least two forms of the flash
- [x] What each choice costs is measured and written in the task: how much later the action runs and the menu is gone, in milliseconds, for the pointer and for the keyboard
- [x] The owner has chosen, for controls and for menus
- [x] The choice is built in the library for every control, with a check that a short click is visible and that the action is not later than chosen; a decision record; an entry in kit/docs/changes.md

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
- 2026-12-27T03:31Z Merged main at the thirty-sixth (head 0c285ddfb). Node tests of components and react: 404 pass, 0 fail; shards check passes.
  - Running on the new pin (no patch): gh-52050997529 (arm64), gh-52051015195 (x86_64).
- 2026-12-27T03:48Z New pin (pin-2026-12-26v, no patch), head 0c285ddfb, thirty-sixth merged: gh-52050997529 (arm64) and gh-52051015195 (x86_64) each 374 PASS, 0 FAIL, 4 UNJUDGED (focus, active.ours, edit-menu.surface, desktop-look: no compositor in the job).
  - press-hold passes in full on both. Handed in to kit-coordinator.
- 2026-12-27T03:50Z press_hold was missing from the interface list core.json (found by the T1825 agent): the hand-in at 0c285ddfb is incomplete. Writing the list and running the unit checks: gh-52052948558.
- 2026-12-27T04:50Z The coordinator: two checks read before the menu's blink has ended and hold the thirty-seventh. Working on branch kit/t1592-checks from 3c2a603ac: first proving the cause, then one repair and a sweep of the checks that choose menu rows.
- 2026-12-27T04:56Z Cause proved (gh-52059148552): for about 100 ms after a row is chosen the tree holds the menu alone. Repaired in tests/lib for both click helpers (kit/t1592-checks, fec57b4d3).
  - A person can meet it too: keys and presses made during the blink are lost (gh-52059351437). Told to kit-coordinator; no product change.
  - Running three times on both processor types: gh-52059639244, gh-52059644729.
- 2026-12-27T04:59Z The coordinator takes the menu's blink out of the thirty-seventh (a press right after a choice must arrive, T1617); the buttons' 80 ms stay. The blink returns in the thirty-eighth on kit/t1592-menu-blink, after a plan. The running passes end; no more are started.
- 2026-12-27T05:05Z The first whole run of the thirty-seventh found that a press or a key right after a choice in a menu is lost: for the 0.1 s of the blink the menu is still there and takes it.
  - Three checks that were there before went red for it (T1617's), on both types of processor.
  - So the thirty-seventh has the buttons' part alone. The menu's blink comes in the build after it, in a form in which the choice runs at once and only the picture stays for the blink.
- 2026-12-27T05:15Z Two trials for the blink.
  - A loop keeps running on a leaving node (gh-52060368545), so a menu in the window needs no renderer patch for the picture.
  - A popup's grabs released while it stays mapped (gh-52061063203, a temporary compositor patch): keyboard and pointer go back with no popup_done, the popup still draws; a press on it still reaches it; a second grabbing popup meanwhile kills the client. Sent kit-coordinator the half page.
- 2026-12-27T05:16Z The coordinator agreed to the blink (go, with four additions: finish ends after 1 s; only the asking client's own chain; our hit test skips the finished popup; lock, a screen going, desktop change and app end take it at once). Branch kit/t1592-menu-blink from 0c67179a1. The check runs on kit/t1592-checks are stopped.
- 2026-12-27T05:19Z Compositor part written (b8333d413): finish in rouge_popup_exit_v1 version 2, with its checks; building and checking: gh-52061908227.
- 2026-12-27T05:56Z Menu blink, state: compositor finish (kit/t1592-menu-blink, checks green; 6 of 10 faults seen red, 4 sharpened and rerunning). Framework side written and pushed: unit tests, typecheck, backend and clippy green; the driving check menu-blink and the menu parts are running.
- 2026-12-27T06:48Z Menu blink: the .key check failed because a menu opened by a click leaves no focus to give back; it now opens the menu from the keyboard (8dab23e61). Running the framework checks with six faults put back one at a time, hosted. Compositor rerun still out.
- 2026-12-27T07:16Z Compositor half green on the 38th (head b36254ce0; gh-52072979845: clippy, 470 unit tests, popup checks). A popup refused from a finished menu was still given the grab it asked for; repaired and seen red first. Head and range sent to the coordinator.
- 2026-12-27T07:27Z Framework half at 10260de91: unit tests, typecheck and clippy green (gh-52073991439). The blink check is green but for one line: in a menu in its own surface, a Space right after Return does not reopen the menu. Trialling whether main does the same. The 50 ms fallback alone was not caught by its check; trying it apart.
- 2026-12-27T07:34Z Both outside readings of the compositor's half are in, with work: seven points in the code, two in the words, six checks to be made sharper. The author has them. The framework's half was read whole and its shape is right. It goes into the fortieth version if it is not ready for the thirty-ninth.
- 2026-12-27T07:39Z The outside readings of the compositor half are repaired on the branch, checks running with each repair taken out. The lost key in a popup surface's menu happens on main too, with no blink (gh-52075055199). Two blink checks that could not fail are replaced.
- 2026-12-27T08:10Z After the merge of the 38th: compositor repairs rerun (the first run's check hung the probe), required behavior parts on arm64 and x86_64 and unit tests running on 66adae76f's framework code.
- 2026-12-27T08:15Z The thirty-ninth version of the desktop is on main (ae8d13980). This piece is planned for the fortieth.
- 2026-12-27T08:30Z Compositor repairs green with each of the seven taken out seen red (gh-52079520762: clippy, 470 unit tests, 21 finish lines); unit tests and clippy green (gh-52079539747). Behavior parts on both processor types still running.
- 2026-12-27T08:34Z Both behavior runs green before the 39th (545 and 546 passed, none failed; image-fonts not judged, the fonts are not on the runner). Merged the 39th (cab255aac); the overlaps read by hand. Running: compositor popup checks with both renderers on both processor types, behavior parts on both, unit tests.
- 2026-12-27T08:53Z The second outside reading found nothing that stops the change; its five small points are done (53c64c9c8), being checked on both processor types.
- 2026-12-27T09:09Z All five points verified on both processor types (gh-52084264725, gh-52084267263; the double-finish check seen red at 0.40 s). The desktop workflow runs on both types on the tree joined with the 40th, kit/t1592-on-40 at 8d052ac4d: run 52086031045.
- 2026-12-27T09:24Z The coordinator took the joined commit into the fortieth (kit/joint-40-2); run 52086031045 on the same desktop/ tree is also its desktop run. Waiting for it, to read the blink's and T1116's steps.
- 2026-12-27T09:34Z The whole desktop workflow on the joined tree is green on both processor types (run 52086031045), read job by job: no check of the last full run is gone, 50 are new. In the fortieth joint branch; its framework run is under way.
- 2026-12-27T09:35Z Desktop workflow 52086031045 green on both processor types: no failed line, the finished-popup and window open and close steps green; only two portal lines unjudged, unrelated. Left to the coordinator to land with the fortieth.
- 2026-12-27T09:35Z Left for the next build: the table of times in the compositor's check has popup_exit at 21 and 22 s, and it takes 47 to 52 s now. Not shown: that the half of the lock and desktop checks that asks for a next menu's grab goes red with a fault.
- 2026-12-27T09:52Z Taken out of the fortieth joint branch again. Its framework run was red in two parts that had not been run on the branch: in a menu with a surface of its own, what is typed in the tenth of a second after a choice is lost, and a menu opened right after another's choice may not get the keyboard. The author looks for the cause; the blink lands with that repaired.
- 2026-12-27T10:16Z The way for the lost keys agreed: the renderer lets go of a finished menu's hold on the keyboard at once, in both places that remember it, and the menu's last picture stays. To be shown: a menu opened during the blink keeps the keyboard, and a key is not lost for longer than on main. The key sent at the very moment of the choice, lost on main too, stays T2001.
- 2026-12-27T10:57Z The renderer's change is green on a clean build (280 PASS, 0 FAIL, then 77 twice more), and two of its three faults turn the checks red. The third, a menu opened during the blink that gets no hold on the keyboard, passed unseen: the check now asks for that and runs again. The red line of the bar's menu read by a screen reader, seen once in the fortieth's first run, is still to be explained.
- 2026-12-27T12:29Z Hand-in run started: kit/t1592-menu-blink with main merged, the renderer pinned to the work branch popup-release-grab (c31c8b74), both processor types.
- 2026-12-27T12:36Z Read whole at b734e598d and joined into the forty-first version, with the renderer's one new patch (PopupHost::release_grab). The joined tree's whole runs are going: framework 52109414893, desktop 52109299390, both processor types and macOS.
- 2026-12-27T13:42Z shell-menus.at-once red, what is known at 13:45Z:
  - The same check on main's code (no blink) fails 2 of 14 runs on hosted x86_64 with the same line (gh-52115020737, trial branch kit/t1592-main-trial).
  - No second menu is opened at all: the press on the bar right after the dock menu's keyboard pick is lost.
  - Being measured: whether the bar's outside-press catcher, still drawn until its next frame, takes it (gh-52117286861).
- 2026-12-27T13:42Z The red line of the forty-first's checks is not the blink's: the same check on main's code fails too, 2 of 14 on x86_64. A press in the menu bar at the very moment of a choice in the dock's menu can be lost, today on main as well. The cause is being measured.
  - The blink waits for that repair and goes into the forty-second version; the forty-first lands without it.
- 2026-12-27T13:58Z The cause of the at-once red is found, and it is not the blink:
  - A press on another surface (the bar) just after a choice in the dock's menu is taken by the outside-press catcher, which that surface still draws until its next frame (traced: 14 ms after the menu closed, gh-52117286861).
  - Main has it too: 2 of 14 on x86_64 (gh-52115020737). With the blink's branch it failed more often in some runs; why was not measured.
  - A person meets it only by pressing within about a frame of their own choice; a busy machine widens that (not measured here).
  - Being tried: with the blink, the catcher leaves at the chosen moment (branch kit/t1592-blink-press, on kit/joint-41-5). It narrows the gap, it does not close it for a slow frame.
- 2026-12-27T14:03Z The repair moves to the renderer, by the coordinator's decision: a press is judged against the view as it is.
  - Trial patch on c31c8b74: before a button or finger goes down, the window or surface takes what is queued and, if its view is behind, builds and lays it out without drawing. Keys, moves and releases are untouched.
  - Being checked with the backend part taken out, 20 runs on each processor type and the menu parts on x86_64. Nothing verified yet.
- 2026-12-27T14:59Z 15:02Z: the first renderer patch (draw the pressed surface if behind) does not work.
  - at-once still red with it (gh-52121881332), and the surface pressed was not found behind.
  - Read: when the press lands, the surface with the closed menu is the one not yet drawn, so the others have not been told.
  - Trying the second: every window and surface that is behind is built before a press, then the pressed one again (gh-52126529326, gh-52126544976, gh-52126561651).
  - Not in the forty-second yet. The backend-only change on kit/t1592-blink-press is not verified.
- 2026-12-27T15:45Z 15:45Z: the second patch is not enough either.
  - at-once red 3 of 20 on x86_64 (gh-52126529326) and 10 of 20 on arm64 (gh-52126544976); one red in the menu set (gh-52126561651).
  - The first patch gave 0 of 40 (19 on x86_64, 20 on arm64); why the two differ is not known.
  - Tracing what each surface holds at a lost press (gh-52132406369, gh-52132416989).
- 2026-12-27T16:03Z 16:05Z, correcting the two earlier entries: neither renderer patch ran for a press on the bar or the dock.
  - These surfaces read their pointer from their own connection (OverlayCore::surface_input), not through window_event, which is all that was hooked.
  - So the first patch's 0 of 40 and the second's 13 of 40 were the runners' variance. at-once repeated 20 times does not tell a repair from none.
  - Trying a third: the same step in surface_input, the pressed surface only; judged with a trace and presses timed to the menu's close, beside a control (gh-52134608304, gh-52134623061).
- 2026-12-27T16:40Z checked: In the same round, the chosen item of a menu, a context menu and a select's list flashes before the menu leaves, with a switch: as today, and at least two forms of the flash
- 2026-12-27T16:40Z checked: What each choice costs is measured and written in the task: how much later the action runs and the menu is gone, in milliseconds, for the pointer and for the keyboard
- 2026-12-27T16:40Z checked: The owner has chosen, for controls and for menus
- 2026-12-27T16:40Z checked: The choice is built in the library for every control, with a check that a short click is visible and that the action is not later than chosen; a decision record; an entry in kit/docs/changes.md
- 2026-12-27T16:40Z On main with the forty-second version (c8de522f3): the chosen row of a menu blinks once as the menu leaves (D249).
  - Still at work: a press on another menu's title, made at the very moment of a choice, is sometimes lost. The version on main before had this too.
- 2026-12-27T16:53Z The third patch (the same step in the surfaces' own input path, the pressed surface only) passes the side-by-side gate:
  - x86_64 (gh-52136384626): with 0 lost of 420 presses, without 7 of 420 (1.7%), all taken by the catcher.
  - arm64 (gh-52136397449): with 0 of 420, without 3 of 420 (0.7%), all taken by the catcher.
  - One machine each, the two builds turn about. Every loss was in a run's first dozen presses.
  - The earlier patches' counts (0 of 40, 13 of 40) were chance: neither ran for these presses.
  - Now running: the menu set ten times with the third patch (gh-52140800595, gh-52140812213, gh-52140826237, gh-52140840398).
- 2026-12-27T16:58Z Pin 9171de1b (904cb592 plus the press repair) is on kit/t1592-press-at-once, head 47f99bc9b, with the patch file, the tables and shell-menus.at-once back. Whole run started: kit 52141371930, desktop 52141372003.
- 2026-12-27T17:21Z shell-menus.slide failing without the patch is the same cause (gh-52141410210): in each of its 4 failures out of 6 runs, the outside-press catcher had taken the press that opens the menu.
  - Cost of the step before a press (gh-52140896127, gh-52140919242, 183/183 passed): the view was behind at 9 of 126 presses on x86_64 and 7 of 126 on arm64; most 0.56 ms then, no measurable time otherwise.
- 2026-12-27T17:32Z Whole menu set with the repair, ten times, clean checks with at-once: 283 passed, 0 failed, 0 unjudged in each (x86_64 five: gh-52140800595, gh-52140812213; arm64 five: gh-52140826237, gh-52140840398).
- 2026-12-27T18:41Z The lost press's repair is on main with 993d12960: none of 840 presses lost in its trials. Open: the comparison entry's list of controls (item 1).
- 2026-12-28T03:26Z reworded item 1 of 'Done when'; it was: A canvas entry to compare, with a switch for how long a press stays visible (as today, and at least three lengths), on buttons, icon buttons, joined buttons, a switch, a checkbox, a row that opens and a card
- 2026-12-28T03:26Z checked: A canvas entry to compare, with a switch for how long a press stays visible (as today, and at least three lengths), on what the owner named: buttons, and the menus' chosen item. Components that show a click in other ways (a switch, a checkbox, a sidebar's row, joined buttons) stay as they are
- 2026-12-28T03:26Z done

## Result

On main (c8de522f3, 993d12960): a short click on a button is seen for 80 ms with no fade; the chosen item of a menu blinks once for 100 ms as the menu leaves (D249). No press is lost while a menu goes: none of 840 in the trials, where 10 were before.

The comparison was narrowed by the owner to buttons and menus: what shows a click in another way stays as it is.
