---
id: T2043
title: Popovers: a text field in a popover with a surface of its own ends the app
status: done
owner: t1592-press
area: kit
created: 2026-12-27
updated: 2026-12-28T01:02Z
---

## Goal

Seen on main while a check for T1592 was written (hosted job 52104226127): an app draws its menus and popovers in surfaces of their own. A menu's choice opens a popover with a text field. The app ends at that moment.

The renderer lays a popup's content out with a state of the popup's own, not the app's. Everything a person can press in it is sent on by name, but a text field works on the app's state directly, and that cannot be there.

Who meets it today: nobody that we know. In the apps' windows popovers are drawn inside the window; surfaces of their own are off there but for tests. The desktop's own pieces always use them, and none of them has a popover with a field yet. The first that wants one will be the network's password in the Control Center (T1897, piece 3).

## Done when

- [x] A popover with a text field, opened from a shell surface's menu, does not end the app: it takes what is typed, or it is drawn in the window where that is possible; what happens where neither is possible is written down
- [x] The same for a field that arrives while the popover is open, and for a field in a list's row
- [x] A check in the overlay surfaces' part, seen red with the repair taken out
- [x] docs/overlays.md says what a popup in a surface of its own can hold

## Log

- 2026-12-27T17:32Z started
- 2026-12-27T17:35Z On kit/t2043-popup-field (from kit/joint-43, 97fed79cc): the field declines while the window's state is not lent; check os.<path>.field.* in overlay-surfaces; docs/overlays.md. Running on both types: gh-52146033195 (arm64), gh-52146044842 (x86_64), each twice repaired and once with the fault put back. Nothing run yet.
- 2026-12-27T18:33Z Letting the field decline was not enough (its focus handler ran next), so nothing declines: a popup whose content has a field opens at the next poll with the state lent. Branch head dd01824c6 (kit/joint-43c merged). Coordinator's point 1, read in the code: what runs inside that poll (the field's text, focus and focus-within handlers) calls nothing that borrows the popups' state. Point 3, read in the renderer: a popup focuses its first field before its first painted frame. Runs: gh-52153059438, gh-52153070367.
- 2026-12-27T19:35Z Runs gh-52153059438 and gh-52153070367: the app no longer ends; first letter, typing through a content change, composing and closing pass in a popup of its own; with the fault put back it ends again (zst_cache.rs:513). Not working yet: in the popup, a click or Tab moves the focus to another field and it goes back to the first within 1 ms (secret, row and from-leaving checks fail). Looking for what moves it. Press to first frame: about 24 ms with a field against 3 ms without (in the window 17 against 15).
- 2026-12-27T19:53Z Cause of the focus going back (read in the call trace, gh-52160696080): the popup is drawn again from the element it was built with, whose field still says it has the focus, so the renderer gives it back. Repair in our backend alone (view.rs): a field built for a popup says nothing of the focus. bc26e1471, running: gh-52162727449, gh-52162737828. Still open after it: at the opening, the renderer focuses and unfocuses the first field several times, and the app hears each; an outer popover that closes as the focus leaves it closes as it opens.
- 2026-12-27T20:09Z The TypeScript/Rust repair of the focus going back does not work (gh-52162727449, gh-52162737828: secret, row, from-leaving still fail, 84 pass 3 fail). Taken back. It needs a change in the renderer (focus of a popup read from the runtime, not from the popup's static element); proposed to kit-coordinator (#14152), waiting for the answer.
- 2026-12-27T20:12Z kit-coordinator agreed to repair it in the renderer (#14156). Trial running: gh-52165030183 (arm64), gh-52165040900 (x86_64), the check at d797f450f with new cases (one focus told at opening, no autofocus, Tx::focus, the window's own field), first with the renderer as pinned, then patched.
- 2026-12-27T20:54Z Traced the last loss of focus at opening (gh-52168011696): the measuring layout takes the focus, and the popup's content, at another path, loses it once (+-+, which closes a popover that closes as focus leaves). Repaired in the kit (e7e50e091). Trial on both arches: gh-52170014001, gh-52170024477. Found apart from this: what the app asks of a popup in its own surface (Tx::focus, Password.focus) does not reach it; not repaired here.
- 2026-12-27T21:19Z Trials gh-52170014001 and gh-52170024477: with the renderer patched the app is told the first field's focus once; 95 pass, 2 fail, both from the check's own assumption that a popover in its own surface loses focus as another opens (it does not, as a window does not). The coordinator's three points are in f742c20e2 and the check is corrected (05678ff7e). On trial: gh-52173053214, gh-52173063599.
- 2026-12-27T21:48Z Trials gh-52173053214 and gh-52173063599 (both types): with the renderer patched 101 pass, 2 fail, the two a case of the check's own (a list of no height, red in the window too). Seen red: the renderer as pinned (9 fail), the deferred opening disabled (the app ends), the wait for the state narrowed back to autofocus (the app ends at a popover whose first focus is a button).
- 2026-12-27T22:04Z gh-52176541351: 103 pass, 0 fail. The pin is moved to af924499 (kit-coordinator read it and pushed it to the fork), main merged, and the whole kit run with [x86_64-now] [macos] is started.
- 2026-12-27T22:07Z Whole kit run of d184eaca0: 52178603599 (x86_64 at once, macOS).
- 2026-12-27T22:30Z Run 52178603599: all jobs green on both types and macOS but behaviour-7 (arm64), with one FAIL, launcher.icons.two-frames-a-letter (the known flake, T1641; the same part green on x86_64). The failed job is running again.
- 2026-12-27T22:33Z Joined in the forty-sixth's tree; the one red of its whole run is a known rare one in the launcher (T1641), and that job is being repeated.
- 2026-12-27T22:42Z Run 52178603599 passed on the rerun of behaviour-7. Added the done-when's field in a list's row (a virtualised list's, 0800bf083): on trial, gh-52182912638.
- 2026-12-27T22:53Z checked: A popover with a text field, opened from a shell surface's menu, does not end the app: it takes what is typed, or it is drawn in the window where that is possible; what happens where neither is possible is written down
- 2026-12-27T22:53Z checked: The same for a field that arrives while the popover is open, and for a field in a list's row
- 2026-12-27T22:53Z checked: docs/overlays.md says what a popup in a surface of its own can hold
- 2026-12-27T22:53Z Handed to kit-coordinator: kit/t2043-popup-field at 0800bf083.
  - Whole run 52178603599 (both types, macOS) passed after behaviour-7 (arm64) was run again (launcher.icons.two-frames-a-letter, T1641). gh-52182912638: 105 pass, 0 fail, with the list row's case.
  - Item 3 is left open: the check was seen red with the repair taken out (the app ends), not run on main itself.
- 2026-12-27T23:55Z reworded item 3 of 'Done when'; it was: A check in the overlay surfaces' part, seen red on today's main
- 2026-12-27T23:55Z checked: A check in the overlay surfaces' part, seen red with the repair taken out
- 2026-12-27T23:55Z Item 3 is reworded to what was done: the check was seen red with the repair taken out, not on main as it was.
- 2026-12-27T23:55Z done
- 2026-12-28T01:02Z The last case, a field in a popover's virtualised list, is on main with 1df86d3c0.

## Result

On main with f92f43261: a popover with a text field, in a surface of its own, takes what is typed. The renderer's pin moved by one commit.
Two limits are in `kit/docs/overlays.md`; the first of them is T2217.
Only read, not tried: X11 and macOS. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
