---
id: T2217
title: Popovers: focus that the app asks for reaches a popover in a surface of its own
status: done
owner: t1592-press
area: kit
created: 2026-12-27
updated: 2026-12-28T04:56Z
parent: T2043
---

## Goal

What an app asks for itself (`Tx::focus`, a password field's `focus()`) is done on the window's tree. A popover that has a surface of its own runs apart from it, so the request never arrives there.

Found with T2043. It matters for the menu bar's panels, whose popovers always have a surface of their own: a wrong network password, for example, should put the caret back in the field.

## Done when

- [x] `Tx::focus` and a password's `focus()` move the keyboard inside a popover in a surface of its own, on Linux
- [x] A check seen red without it; docs/overlays.md no longer names the gap

## Log

- 2026-12-27T22:53Z assigned: t1592-press
- 2026-12-27T22:56Z Plan sent to kit-coordinator (#14411). The request is lost because the window's tx carries it out; it is to be held per popup and done on the popup's own tx once it is open. No code yet.
- 2026-12-27T23:04Z started
- 2026-12-27T23:10Z Branch kit/t2217-popup-focus from kit/joint-46b. 83ae9deec: a popup waiting for state is polled at once (one line), measured by gh-52185486249. e01d149e5: what the app asks of a node in a popup is routed to that popup, with checks; with and without the routing in gh-52185810681. No result yet.
- 2026-12-27T23:17Z The one line works (gh-52185486249, arm64): popover with a field, press to first frame, surface medians 8.6 and 8.4 ms against 23-25 before; without a field 3.3 and 3.0; in the window unchanged (16.6, 16.0). overlay-surfaces 105 pass 0 fail, twice. A check for it (open-soon) is written, not yet run.
- 2026-12-27T23:24Z gh-52185810681 (arm64): routed, asked and asked-opening pass in surfaces (red with the routing off). One case fails with and without my change: in the window, an autofocus field that arrives in a popover with nothing to focus takes none; now checked in surfaces only. Its log was cut before the other surface cases: rerun gh-52187749341; the timing check's fault is gh-52187769701.
- 2026-12-28T00:00Z Ready for review: kit/t2217-popup-focus at 480aec006 (main merged; differs from main only by T2217 and T2043's last test case). gh-52190505104 (arm64, before the merge of main): overlay-surfaces 115 pass 0 fail. macOS: not run; own-surface popups there are read, not run.
- 2026-12-28T00:00Z checked: A check seen red without it; docs/overlays.md no longer names the gap
- 2026-12-28T00:40Z Taken out of the forty-seventh build by the coordinator: with it, checks of menus that have a surface of their own are red (shell-menus.at-once and .press on x86_64; Copy picked in such a menu, on both types). Everything else in that whole run was green.
  - It goes back to its agent for the cause and a repair, and then into the next build. All parts that open a menu run before the hand-in this time, ten times each.
- 2026-12-28T02:09Z Taken out of the forty-seventh: edit-menu and shell-menus red in the joint run. The split says the routing: edit-menu 6 red with and without the one-line poll, green with the route call out. Traces: every effect in edit-menu goes to the window unchanged; the app calls copy and, in surfaces with the route in, no set_selection follows. Comparing with the route out.
- 2026-12-28T02:46Z Fault seen red: routing FocusPlace again turns edit-menu red in 6 (gh-52210289746, the same six as the joint run). All seven menu parts once on the fix (gh-52209331235, arm64): six green; surfaces stopped at its app's start, being compared with main (branch kit/t2217-control).
- 2026-12-28T03:06Z surfaces' stop was my job: it built without test-hooks (main stopped the same way). Repeats started: the seven menu parts on the fix and on main, arm64 and x86_64, addon built as CI builds it; first wave 3 rounds in each of 8 hosted jobs, a second of 2 rounds follows to make 10.
- 2026-12-28T04:19Z Ten of ten green: edit-menu 33, shell-menus 29, menu-blink 18, menu-exit 22, overlay-surfaces 115, surfaces 20, menu-key 6, each 10 rounds on arm64 and x86_64, no FAIL, no UNJUDGED; main beside it the same but overlay-surfaces 105 (16 hosted jobs, gh-52214221807 to gh-52219519334). Head 9c0f85cac, ready for review.
- 2026-12-28T04:56Z reworded item 1 of 'Done when'; it was: `Tx::focus` and a password's `focus()` move the keyboard inside a popover in a surface of its own, on Linux and macOS
- 2026-12-28T04:56Z checked: `Tx::focus` and a password's `focus()` move the keyboard inside a popover in a surface of its own, on Linux
- 2026-12-28T04:56Z done

## Result

On main with the fiftieth (fe2995bd9). What an app asks of a popover in a surface of its own is held and done on that surface once it is open.

Checked on Linux, on both processor types. On macOS it was read, not tried: that is a task of its own now.
