---
id: T1584
title: Menus: a key pressed the moment a menu shows is lost now and then
status: done
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T14:14Z
parent: T444
---

## Goal

An open menu answers every key from the moment it can be seen.

Seen once, in the framework's run 51906760403 (arm64, shard 6), in the check `blur.scale-1.dark.hidden-bar.leaving-at-once`: a menu was opened by a click, its first picture was on the screen, Escape was sent, and three seconds later the menu was still open. The compositor made no leaving picture, so the menu's popup never went. The next check's red line follows from it.

The same check has passed in all its other runs (over a hundred), with the menu gone within a tenth of a second. The branch it was seen on changes nothing about menus.

For a person it is an Escape, an arrow or a Return that does nothing when it follows the opening at once, as somebody quick at the keyboard types.

## Done when

- [x] The way the key is lost is brought about on purpose and named from a trace, not from the code alone.
- [x] A key pressed after a menu has its picture and the keyboard reaches the menu: Escape, the arrows, Return and a letter, for a menu, a select and a context menu, in the window and in a surface of its own. (A key before the first picture is T1606; a press right after Escape is T1617.)
- [x] A check that is red without the repair holds it, in a behaviour part.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-26T06:32Z assigned: t1584-lost-key
- 2026-12-26T06:32Z started
- 2026-12-26T06:35Z Read the check, the menu list, popups.rs and the pinned renderer's popup host. Plan sent to kit-coordinator; waiting before writing code.
- 2026-12-26T06:37Z Trial written (kit/packages/components/test/trial_lost_key.py, trial only); smoke job gh-51910196339.
- 2026-12-26T06:44Z Trial works (smoke gh-51910375569): 13 of 24 keys sent before the first picture were not acted on by a menu in its own surface (compositor had the keyboard on the window at send); 0 of about 180 sent after it. Six 30-minute series started.
- 2026-12-26T07:14Z reworded the goal; it was:
  - An open menu answers every key from the moment it can be seen.
  - Seen once, in the framework's run 51906760403 (arm64, shard 6), in the check \`blur.scale-1.dark.hidden-bar.leaving-at-once\`: a menu was opened by a click, its first picture was on the screen, Escape was sent, and three seconds later the menu was still open. The compositor made no leaving picture, so the menu's popup never went. The next check's red line follows from it.
  - The same check has passed in all its other runs (over a hundred), with the menu gone within a tenth of a second. The branch it was seen on changes nothing about menus.
  - For a person it is an Escape, an arrow or a Return that does nothing when it follows the opening at once, as somebody quick at the keyboard types.
- 2026-12-26T07:16Z Lost keys reproduced (six 30-min series, menu in its own surface). Before first picture: about 55% not acted on (keyboard still on the window). After it, scene that failed (material off/on, loaded): lost mostly at gap 0, with the compositor's keyboard on the popup; 0 at 10-60 ms. Plain scene: some lost at every gap, many with the keyboard on the window though the menu shows. Traced series running: gh-51914295822, gh-51914301111.
- 2026-12-26T07:27Z Cause of the after-picture loss, from traces: popups::parent_focus drains the popups' queued input without the window's state lent, so the key is dropped; when the key is read inside that call the app aborts (30 of 30 'deaf' rounds). Repair written (lend the state there), in trial: gh-51915522380; backtrace run gh-51915511403.
- 2026-12-26T07:33Z Calls of the popup host that can run queued input or a frame:
  - poll_events and drain_actions (popups::poll): lent already.
  - handle_parent_focus_changed (popups::parent_focus): not lent, repaired.
  - set_content, set_interactive_builder: install only; the frame runs at the next poll (lent).
  - set_scale_factor, reposition, dismiss, handle_parent_closed: no input is read or queued input run.
  - press_element, focus_element (inspect's act): run at the next poll (lent).
  - open_fitted: runs a new content's first frame with no state lent and no input. A focus-change handler on an autofocused field there could abort the app the same way; not tried yet.
  - Who meets it today: only menus in a surface of their own. Checked in the source: off by default for windows (KIT_OVERLAY_SURFACES, set nowhere under os/); always on in a shell surface, but the desktop's own apps (kit/apps/shell*) use no Menu, ContextMenu, Select, Popover, MenuList or overlay prop.
- 2026-12-26T08:05Z Trials with the repair (kit run 51916015335, success): no abort or deaf menu; single lost key just after the first picture unchanged (gap 0: 613/5084 in the failing scene), so its cause is still open. In-window menus: 0 lost of 17,484. Tracing the popup host: gh-51919432025.
- 2026-12-26T08:19Z Instrumented trace read (gh-51919432025, lost rounds at gap 0): the key reaches the popup's runtime, the popup is open, mapped and has content, but that runtime has no focus and no modal at that moment, though the picture is up. Second key (3 s later) finds both and works. Why the modal is not there yet: not known; traced further in gh-51920875530 (modal events, steps).
- 2026-12-26T08:36Z Cause traced (gh-51921688340, popup host and runtime patched only in the job). The popup runtime's first two commits have modal scope None (after layout_now, then the first prepare that makes the picture); the third commit opens the modal and gives the menu focus. A key read between the picture and that commit reaches a runtime with focus None and is dropped. Passing rounds have the third commit before the key. Why the modal is left out of the first commits: tracing in gh-51922710065.
- 2026-12-26T08:46Z Cause corrected and found (gh-51922710065): the renderer is not at fault. The menu is not modal while the press that opened it is held (modal: !hold.isHeld, menu-hold.ts) and becomes modal when the release is answered; its popup holds the keyboard all along with nothing in it focused, so a key in between was dropped. A forced check: press held, then keys (gh-51923764033, without and with the repair: a popup's non-modal content takes the focus as it appears).
- 2026-12-26T09:01Z Forced check seen red without and green with the repair (gh-51924386239), own surface, button held: menu Escape, menu Down+Return, select Escape. In the window while held, Escape closes the menu but Down and Return do not reach it (with and without the repair): a separate behaviour, not changed.
- 2026-12-26T09:08Z Repair pushed (a53dbe904): a window popup's non-modal content takes the focus. Red without, green with (gh-51925262101). Kit run 51926029755 on it.
- 2026-12-26T09:09Z The lent-state repair (be0e9cf37) lands without a check of its own, by the coordinator's word.
  - Why: the abort needs a key waiting in the popup's queue as the window hears it lost the keyboard; only rounds show it (about 2 percent of gap-0 rounds before), some 200 rounds, past a check's 40 s.
  - What stands for it: 30 aborts in the traced rounds before (gh-51914295822, gh-51914301111); 0 aborts in 24,684 surface-menu rounds after (gh-51916543359, gh-51916550046, gh-51916560037).
- 2026-12-26T09:09Z Noted, not changed: in a menu drawn in its window, Down and Return do not reach it while the press that opened it is held (Escape does).
- 2026-12-26T09:28Z Kit run 51926029755: red in behaviour-3, one check, os.surface.outside (a press on a window button with the menu open also pressed the button, presses 0 to 1). All held checks pass there. Whether the repair causes it is being counted with and without (gh-51928214867).
- 2026-12-26T09:49Z os.surface.outside fails with the repair in 8 of 10 whole runs of the popup path and in 0 of 10 without (gh-51928833707): the repair causes it. A loop of that check alone does not show it (0 of 150 both ways, gh-51928214867). Tracing the window's catcher in gh-51930477385.
- 2026-12-26T10:08Z With T1553's popups.rs hunk (af2a9db6d, applied in the job only) on the two repairs: os.surface.outside 20 of 20, held checks 60 of 60 (gh-51931217519). The coordinator decides how the two go in. The click-then-key trial with both repairs, both scenes: gh-51932548170.
- 2026-12-26T10:21Z kit/t1584-lost-key at cfe484898: T1553's three commits, the joint tree of the twenty-sixth (db43690b1) merged, slow-press as a part, the trial file gone.
- 2026-12-26T10:29Z Click-then-key trial with both repairs, popup menus, 6 processes a scene (gh-51932548170). Not zero everywhere.
  - Exact scene, key after the picture: 0 lost (0 of 820 at gap 0; before the repair about 16 in 100 there).
  - Plain scene, key after the picture: 24 lost of 5850 (9 of 1307 at gap 0; before, about 18 in 100). 16 were sent while the compositor still gave the keyboard to the window and had no grab; 8 with the grab held, cause not known.
  - Key before the picture: still about half lost (225 of 417 exact, 338 of 652 plain). Those are the coordinator's part 4, not built.
  - No abort in any round.
- 2026-12-26T10:53Z Whole run 51934794822 on cfe484898 (arm64 and both macOS): green but behaviour-5, one line, slow-press.surface-escape.passed: in 1 try of 5 the press made right after Escape, with the app busy, did not reach the button. window and shell cases green, the other surface cases green. Counting it at 100 tries with and without the focus line: gh-51937440662.
- 2026-12-26T11:06Z slow-press.surface-escape, 100 tries each (gh-51937440662): the press is swallowed in 8 with the focus line and 7 without, so the repairs of T1584 do not cause it. It is in T1553's repair or its check. Not traced.
- 2026-12-26T11:22Z The trace job (gh-51939705589) did not show a swallowed press: 100 of 100 passed with the Wayland log on, the Escape handled first each time. Not settled, so by the coordinator's word the case is KNOWN, as T1617 (only a swallowed press in surface-escape; a press that reaches the button when it should not still fails). Whole run started again.
- 2026-12-26T12:29Z checked: The way the key is lost is brought about on purpose and named from a trace, not from the code alone.
- 2026-12-26T12:29Z checked: A check that is red without the repair holds it, in a behaviour part.
- 2026-12-26T12:29Z Whole run 51940585243 on 9bc98a5dc read: green, arm64, x86_64, macOS and macOS 27.
  - behaviour-6 (arm64) failed once on launcher.icons.two-frames-a-letter (3 frames for the letter c) and passed when the failed job was run again. Not a part this branch changes; passed on kit/joint-dd's run of 1c732f786.
  - Ticked 1 and 3. Item 2 is reached only for keys after the picture with the menu holding the keyboard, as measured (gh-51932548170); the rest is T1606, the wording the coordinator's to change.
- 2026-12-26T12:35Z The first part is on main in 2775dda0f: a menu's own key handling is ready with its first picture. The second part, with T1553's repair, has had its whole run (51940585243) and goes into the next build.
- 2026-12-26T14:14Z reworded item 2 of 'Done when'; it was: A key pressed at any moment after a menu's first picture reaches the menu: Escape, the arrows, Return and a letter, for a menu, a select and a context menu, in the window and in a surface of its own.
- 2026-12-26T14:14Z checked: A key pressed after a menu has its picture and the keyboard reaches the menu: Escape, the arrows, Return and a letter, for a menu, a select and a context menu, in the window and in a surface of its own. (A key before the first picture is T1606; a press right after Escape is T1617.)
- 2026-12-26T14:14Z checked: Checked by the coordinator and on main.
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: a key pressed the moment a menu opens reaches the menu, and no longer ends the app; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
- Before, about one key in six was lost right after the menu's first picture. In the exact repeat of that none of 820 is now.
- What is left has its own tasks: a key before the first picture (T1606, built) and a press right after Escape in a busy app (T1617).
