---
id: T583
title: Compositor: the keyboard returns to the parent as soon as its grabbing popup goes
status: done
owner: resize corners agent
area: kit
created: 2026-12-22
updated: 2026-12-23T02:25Z
---

## Goal

Found while moving menus to surfaces of their own (T535): when a popup that holds the keyboard is destroyed, our compositor does not give the keyboard back to its parent window at once. The popup's grab ends only at the next input.

What a person would see: a menu closed with Escape leaves its window looking inactive until the next key or click, and the first input after it pays for a whole redraw of the window as it becomes active again (measured in the app's trace: 34 to 41 ms from press to view against 19 to 21 on the software GPU).

It concerns every toolkit's popups, not only ours.

The framework's side keeps a window's active look while its own popup holds the keyboard (T535); this task is the compositor's side.

## Done when

- [x] When a grabbing popup is destroyed or dismissed, the keyboard goes back to its parent (the popup below it, or the window) in the same turn, with no input needed; a check on both painters
- [x] A key pressed right after a menu closes reaches the window: a check that sends Escape then a letter, with no pointer event between
- [x] Nested popups: closing the inner one gives the keyboard to the outer one, not the window
- [x] The whole headless check passes; the README says it

## Log

- 2026-12-22T23:20Z started
- 2026-12-22T23:21Z The cause, read at Smithay's pin 82b88fd4: PopupKeyboardGrab moves the keyboard only in its own input, input_repeat and set_focus. Nothing reacts to a popup's destruction, so the keyboard leaves a destroyed menu only at the next key.
  - has_ended() reads the grab's active list, which loses a destroyed popup only in PopupManager::cleanup(), called once a frame (render.rs).
  - The compositor's own dismissal (a press outside) already gives the keyboard back in the same turn.
  - Proposed to the coordinator, on our side only: in popup_destroyed, when a popup keyboard grab is set, clean up and set the focus to the destroyed popup's parent through the grab. Writing the checks meanwhile.
- 2026-12-22T23:26Z Built on our side, nothing patched in Smithay (the coordinator agreed, with the pointer grab in this task):
  - popup_destroyed calls popup_gone (state.rs): it cleans up the popup manager, then gives the keyboard to what the grab holds (the menu below, or the window), and ends both grabs once no grabbing popup is left.
  - ClientGrab keeps the PopupGrab.
  - The probe names popup and submenu in kfocus, has keys-on and submenu-destroy.
  - The headless step popup_keyboard covers 5 cases: destroy with no input, Escape then a letter, a click after Escape with the pointer over the menu, nested, and the app gone.
  - Commit ec96f454 [skip ci]. Remote job 20261222-232614-7ac8: the step on the base's state.rs (to see it fail), then the unit tests, clippy and the whole check.
- 2026-12-22T23:33Z Waiting: remote job 20261222-232614-7ac8 has been queued for a slot (2 kit jobs at once) since 23:26Z.
- 2026-12-22T23:44Z First remote job (20261222-232614-7ac8):
  - On the base's state.rs the step fails as expected: after a menu is destroyed the keyboard stays on it (kfocus none, grabs held) until the next input.
  - With the change, cases 1, 2, 3 and 5 pass on both renderers, with 109/109 unit tests and clippy clean.
  - The nested case fails on both builds, base and branch: right after the submenu opens, the keyboard grab is already gone and the keyboard is on the window. I'm looking into it, with the log printed by the step.
  - Case 3, as the coordinator asked: a still right click after Escape, delivered once, with the focus order checked. It passed on the base as a moving left click, so it is now a still right click.
- 2026-12-22T23:54Z The nested failure is a second cause, in Smithay (pin 82b88fd4): PopupPointerGrab::unset ends the keyboard grab whenever the keyboard grab carries the old pointer grab's serial.
  - A submenu grabbed with its menu's serial (a submenu opened by hover) therefore loses the keyboard grab the moment its pointer grab replaces the menu's. Main does it too.
  - Proposed to the coordinator: in grab(), set the keyboard grab under a fresh serial, then the pointer grab, then the keyboard grab under the grab's serial. No focus moves. Waiting for the answer before writing it.
- 2026-12-23T00:04Z The first job's whole check (cases 1 to 5 of the first change): 2525 PASS. The only 2 FAIL were the nested case, on both renderers, and no other step changed. The 54 tracebacks are T578's, not merged yet.
  - The coordinator agreed to fix the nested grab on our side, with conditions: the reason written at grab(), checks with the submenu's serial from hover and from a key, no leave or enter told to the window, and a press outside still dismissing the whole chain at once.
  - Commit a4c85742 [skip ci]: grab() sets the keyboard grab under a fresh serial, then the pointer grab, then the keyboard grab under its own serial. docs/upstream.md starts the compositor's list of library workarounds, and the README names it.
  - Remote job 20261223-000408-67e7: the step on the base's state.rs, then the branch's unit tests, clippy, the step and the whole check.
- 2026-12-23T00:34Z Job 20261223-000408-67e7, head a4c85742:
  - On the base's state.rs the step fails 14 of 24, including the submenu grabbed with its menu's serial (kevents leave:popup,enter:submenu,leave:submenu,enter:main; no keyboard grab left). The submenu with a key's serial opens correctly on the base, as expected.
  - On the branch the step passes 24 of 24 on both renderers. Unit tests 109/109, clippy clean.
  - Whole headless check: exit 0, 2536 PASS, 0 FAIL, 1 UNJUDGED (pixman frame time, machine loaded). The 54 tracebacks are T578's, not on main yet.
  - Case 3's pointer was not over the menu: it passed on the base because of the focus order, not a lost press. It now stands on the menu itself (commit 940ef256). Job 20261223-003407-98bf runs the step alone on the base and on the branch.
- 2026-12-23T00:37Z Job 20261223-003407-98bf, head 940ef256, the step alone:
  - On the base: 14 FAIL. The right click after Escape now has the pointer on the menu (at 45,25 of it). The press arrives, but with the keyboard's enter late, at the click: order kenter press release. That is the menus agent's 'focus true at the click'.
  - On the branch: 24/24 PASS, order press release.
  - Ready for a hosted run on the coordinator's word.
- 2026-12-23T00:37Z checked: When a grabbing popup is destroyed or dismissed, the keyboard goes back to its parent (the popup below it, or the window) in the same turn, with no input needed; a check on both painters
- 2026-12-23T00:37Z checked: A key pressed right after a menu closes reaches the window: a check that sends Escape then a letter, with no pointer event between
- 2026-12-23T00:37Z checked: Nested popups: closing the inner one gives the keyboard to the outer one, not the window
- 2026-12-23T00:37Z checked: The whole headless check passes; the README says it
- 2026-12-23T00:37Z The coordinator, 2026-12-23: the agent's work read (the diff of the state file and its report). Both causes are cured on our side with no patch to the library: a popup gone moves the keyboard in the same turn to the menu below or the window, and ends both grabs once no grabbing popup is left; a submenu opened with its menu's serial keeps its keyboard grab by taking it in three steps, with the library's reason written at the place. The step's lines were seen to fail on main first (14 of 24) and pass on the branch (24 of 24, both painters).
  - Before the hosted run: the branch takes main, which holds the check that fails a step on an unraised traceback (T578); its 54 tracebacks must be gone, not passed over.
  - No outside reading: nothing new that a client can ask.
- 2026-12-23T00:38Z Merged origin/main (T578 included) as bcc39686. Added the third row of docs/upstream.md, Smithay's focus_changed not called when the focus is unset (35a26c21).
  - Remote job 20261223-003825-01fd on the merged head: build, unit tests, clippy, and the steps around popups, grabs, focus and keys.
- 2026-12-23T00:59Z On the merged head 35a26c21 (main with T578): the steps popup_grabs, popup_keyboard, focus_after_menu, desktop_press, first_click, stuck, holds, scale_review, system_keys, focus_feed and modes give 582 PASS, 0 FAIL, 0 tracebacks, unit tests 109/109, clippy clean (job 20261223-003825-01fd).
  - The coordinator added the rule for a press outside a menu (D63: consumed, no client gets it, the keyboard stays on the menu's window), and the menus agent's case: no focus at the first click on the menu's window after such a dismissal.
  - Case 5 now covers both, on another app's window and on nothing (7d764e4e). Job 20261223-005509-3a4d runs it on main's state.rs and on the branch. It is queued.
- 2026-12-23T01:08Z Waiting: job 20261223-005509-3a4d has been queued for a slot since 00:55Z (both kit slots busy).
- 2026-12-23T01:14Z Press outside a menu (the coordinator's rule, D63):
  - Today the dismissing press IS delivered to the other client (button events 2 = the press and its release), on main and on the branch. Smithay's PopupPointerGrab::button delivers it after it ungrabs.
  - A press on nothing already passes.
  - Proposed to the coordinator: consume it in button_input before pointer.button. Waiting for the answer.
  - The menus agent's 'no focus at the first click after' does not reproduce in the probe, on main or on the branch.
- 2026-12-23T01:14Z The coordinator, 2026-12-23: a third part, agreed. Today the press that dismisses a menu is also delivered to the window of the other app under the pointer (the library's popup grab does so), which then takes the press and its release. By the coordinator's ruling (the classic behaviour, D63) that press is consumed: the chain is dismissed, no client gets the press or its release, nothing is activated or raised, and the menu's own window keeps the keyboard. Done in our input path, not in the library, with its lines in the check and a row in the list of differences we keep.
  - The menus agent's second finding (the menu's own window without focus at the next click) did not reproduce in the agent's probe; it is tried again with the menus agent once the consumed press is in.
- 2026-12-23T01:18Z The coordinator agreed: a press outside a menu chain is consumed (D63). Its conditions: nothing activated or raised, the next press there a normal first press, a press on the menus' own app still goes through the grab, the bar counts as another client, the README says what a wheel turn and touch do, and an upstream row says it is a difference we keep.
  - Commit 5a…: menu_press_outside in button_input, with checks on another app, the bar and nothing, the next first press, the own-window press and the wheel. README and docs/upstream.md updated.
  - Merged main again (f7b43c98). Job 20261223-011811-3ac7: the step on main's state.rs, then the branch's unit tests, clippy and the popup steps.
- 2026-12-23T01:32Z Hosted run 51217000611 on f7b43c98 failed in part 4: the check itself died on pixman. After B was raised, the search for a free point of A found none (on_a None, TypeError). The run was started by my merge push, whose commit message had no [skip ci]: my mistake.
  - The consumed-press lines all passed there.
  - Fix (3e64766b): the step places its windows itself with the compositor's drag. Each point is checked clear of the other windows, and a FAIL line with the windows' rectangles is printed where one is not. Nothing is ever indexed when None.
  - Job 20261223-013201-9389: the popup steps at 2 and 4 CPUs.
- 2026-12-23T01:38Z Waiting: job 20261223-013201-9389 has been queued since 01:32Z behind two kit jobs.
- 2026-12-23T01:50Z Job 9389 at 2 CPUs: the step's new point helper was named free, which shadowed the step's free grabs value, so 8 lines a renderer failed though their readings were right. Renamed in 143b90f3.
  - The new lines passed there: the own window's press, the wheel, and the next first press.
  - Job 20261223-015038-50e3 runs again at 2 and 4 CPUs.
- 2026-12-23T02:10Z Job 20261223-015038-50e3, head 143b90f3: the popup steps at 2 and at 4 CPUs, 610 PASS, 0 FAIL, 0 UNJUDGED, 0 tracebacks each time. popup_keyboard takes 17.7 s (pixman) and 17.8 s (gles); STEP_SECONDS updated (00b4854c).
  - Head 00b4854c sent to the coordinator for the hosted run. Main's 4 newer commits touch no compositor file.
- 2026-12-23T02:11Z The coordinator, 2026-12-23: hosted desktop run 51217000611 (f7b43c98) read: three compositor parts and the touchpad part green; in the fourth, 252 PASS and 0 FAIL, the consumed-press lines among them on the CPU painter, then the step's script stopped on a point it could not find on a covered window. Fixed by the agent (the step places its windows itself; a point not clear is a FAIL line, not a stop), with the popup steps at 2 and at 4 processors on the build machine: 610 PASS, 0 FAIL, 0 UNJUDGED each. A new hosted run is started on 00b4854c.
- 2026-12-23T02:23Z The menus agent's part on this head (run 20261223-021644-4db8, its branch at 23d9b43a1 with this compositor):
  - 45/45 PASS at 2 and 4 CPUs, FIXED for os.surface.focus-away-consumed and os.surface.right-click.
  - On main's compositor the same part gives 43 PASS, with both lines KNOWN.
  - The no-focus line is gone. Sent to the coordinator.
- 2026-12-23T02:24Z done
- 2026-12-23T02:25Z Landed by the coordinator as ef3e554d (hosted run 51225636591). Cleaned up:
  - On the remote machine: job 20261223-022436-0644 found nothing of T583 or T578 left on slot 1, in /tmp or under build/. My jobs wrote only /tmp files in their own container, each removed at the job's end.
  - In my worktree: the build/t583 and build/t560 scratch folders removed.

## Result

Landed on main as ef3e554d (one signed commit, 5 files).
On our compositor, the keyboard now returns to the window in the same turn when an app destroys its menu, with no input needed; a submenu keeps its keyboard grab; and a press outside an open menu, on another app's window, on the bar or on nothing, is consumed: the menus close, no app receives the press or its release, nothing is activated or raised, and the next press on the other window behaves as a first press.
Read by the coordinator: hosted compositor run 51225636591 on 00b4854c, four parts and the touchpad part green, 0 FAIL, 0 tracebacks, the 26 lines of this task passing on each painter; one frame-time line unjudged on a loaded runner, as on main.
With it the menus' own check (T535) passes its two marked lines: the dismissing press reaches no other app, and a right-click after a menu closed opens at once.
The compositor now keeps a list of what it works around in its libraries (desktop/compositor/docs/upstream.md): three behaviours, and the delivered press as a difference we keep by our own rule; reporting any of it upstream is the owner's call each time.
A stated limit: one seat.
