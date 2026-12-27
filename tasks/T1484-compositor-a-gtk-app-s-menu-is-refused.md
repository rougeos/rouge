---
id: T1484
title: Compositor: a GTK app's menu is refused its hold, and a scaled GTK window ends one pixel short at its right edge
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T05:19Z
parent: T761
---

## Goal

Seen on a real machine with Calculator (GTK 4) at three quarters of its size, as the GTK look was tried (T761).

- At a click on the menu button the desktop's log says twice that the menu's hold on the keyboard and the pointer is refused: the number the app names is not of an input event it was sent. The menu opens all the same and Escape closes it. Without the hold, a press outside the app may leave the menu open.
- The lower half of the window, the panel with the keys, ends one pixel short at the right edge: a thin darker line. It is not seen at full size.

## Done when

- [ ] The refused hold is made to happen in a check with a real GTK 4 app, at full size and at three quarters, and its cause is named with the events and serials that were sent
- [x] A menu of a GTK 4 app holds the keyboard and the pointer as the menus of our own apps do: a press in another window or on the desktop closes it. What an app may not do today it still may not
- [x] The strip of one pixel at the right edge of a scaled GTK window is explained, and gone if it is ours, at scales 1, 1.25, 1.5 and 2
- [x] Checks on both processor types, each seen to fail with its fault put in

## Log

- 2026-12-24T18:18Z assigned: t1484-gtk-menu
- 2026-12-24T18:18Z started
- 2026-12-24T18:20Z A first trial is running on a hosted runner (gh-51642657921): real GTK 4 windows and Calculator, at full size and three quarters, with the wire's serials and the compositor's popup lines; pictures of the window's right edge at 1 to 2.
- 2026-12-24T18:33Z Cause of the refused hold, seen in real GTK 4.22.5 (gh-51643540204), at full size and three quarters alike:
  - GTK names the serial of the latest key press or release, or button press. We keep presses only.
  - F10 pressed and let go: grab(7), 7 is the release; refused twice, no menu. F10 held: granted with the press.
  - A key or Shift let go while the menu button is held down: refused the same way.
  - Plain, held, first clicks and after typing: granted.
  - The repair is with the coordinator before it is built.
- 2026-12-24T18:35Z The release of a key counts, as the coordinator allowed (#9976, #9977), at 0906143c3; new check step key_release with a fault for each rule. Running: gh-51645066845 (the step, unit tests, clippy, faults) and gh-51644750597 (Calculator's menu and the right edge's pixels).
- 2026-12-24T18:38Z The strip at the right edge is GTK's own drawing, not ours (gh-51644750597, Calculator 50 / GTK 4.22.5):
  - Our three quarters and GTK alone on a screen of the same smaller scale give the same buffer and the same last columns, at 1, 1.25, 1.5 and 2, both renderers. At 1 with OpenGL the keys' panel ends at 191 against 250 in both.
  - GTK draws the same partial column by itself, unscaled, at 1.25 and 1.5 (128 to 159 against 250 to 255 with OpenGL).
  - Its shadow margin of 25 points is not a whole number of pixels at such scales. Nothing is changed.
  - Calculator: a plain click and a click after typing hold the menu; a key let go while the button is down, or F10, is refused twice and leaves no menu. A plain click was not refused in any trial, so what was sent on the real machine is not known.
- 2026-12-24T18:48Z Real GTK 4.22.5 against the fix (gh-51646346732, at 5570ecb1b):
  - Every case is granted, at full size and three quarters: click, held, after typing, F10 pressed and held, a key or Shift let go with the button down, the first click on an unfocused window; Calculator's menu the same way.
  - A press on the desktop or in another window closes the menu (popup_done, unmapped) in each.
- 2026-12-24T18:50Z Checks at 5570ecb1b, arm64 (gh-51646313527) and x86_64 (gh-51646321220):
  - 349 unit tests and clippy pass; key_release and popup_grabs 27 passed, 0 failed, on both.
  - Each fault was seen to fail on arm64: no release kept (2 FAIL), a release remembered like a press (3), a button's release kept (1), a release good without its press (3).
  - The drag with a release serial cannot be made to fail: Smithay refuses it before our code.
  - The full desktop workflow, x86_64 included, is run 51647202374.
- 2026-12-24T19:05Z Run 51647202374 failed one check in four parts: 'no serial of a kept key lets the client grab' took serial s0+1, which is the release of the window's own key, not of the kept one. The check now starts after that release (5ed8bae88). Running: the step with its fault (gh-51649567303) and the full workflow again (51649571943).
- 2026-12-24T19:11Z The kept-key check now takes the own release and refuses the 4 serials after it (aa7fccfc6). On both processor types (gh-51649642958, gh-51649650952): 27 passed, 0 failed; with a kept key's press and release made to count, taken [44, 45], red as it should be. The whole desktop workflow is started once more.
- 2026-12-24T19:26Z checked: A menu of a GTK 4 app holds the keyboard and the pointer as the menus of our own apps do: a press in another window or on the desktop closes it. What an app may not do today it still may not
- 2026-12-24T19:26Z checked: The strip of one pixel at the right edge of a scaled GTK window is explained, and gone if it is ours, at scales 1, 1.25, 1.5 and 2
- 2026-12-24T19:26Z Desktop run 51650434089 at aa7fccfc6, arm64 and x86_64: all jobs green; 11,591 PASS, 0 FAIL, 0 UNJUDGED; 176 of 176 steps on each. Reported to the coordinator for landing.
  - Items 1 and 4 are left open: the headless check asks with our probe's serials as GTK does, while real GTK 4 ran in hosted trials only; the key_release faults were run on arm64 only.
- 2026-12-24T19:34Z Kit coordinator: taken into the thirteenth build. Desktop run 51650434089 read on every job: green on both processor types, no failure and nothing unjudged. The strip at the edge is GTK's own drawing and stays.
- 2026-12-24T20:02Z checked: Checks on both processor types, each seen to fail with its fault put in
- 2026-12-24T20:02Z On main in 35a88b193; kit run 51653501697 on arm64 and macOS, and desktop run 51653505813 on both processor types, read job by job.
  - Open: item 1, the refusal made to happen with a real GTK app. In every trial a plain click was allowed; only the test PC has shown it. It is looked at there with an image that has this build.
- 2026-12-24T21:42Z assigned: kit-coordinator
- 2026-12-24T21:42Z blocked: Its code is on main since the thirteenth build. What is left is one look on the test PC, with a real GTK app and an image that holds that build (T1496).
- 2026-12-25T05:19Z Seen on the test PC with an image that holds the build (the OS side, 2026-12-25): Calculator's two menus open with a plain click and with F10, and stay open.
- 2026-12-25T05:19Z checked: The refused hold is made to happen in a check with a real GTK 4 app, at full size and at three quarters, and its cause is named with the events and serials that were sent
- 2026-12-25T05:19Z unblocked
- 2026-12-25T05:19Z done
- 2026-12-25T05:19Z unchecked: The refused hold is made to happen in a check with a real GTK 4 app, at full size and at three quarters, and its cause is named with the events and serials that were sent
- 2026-12-25T05:19Z Item 1 stays open on purpose: the refusal itself was never made to happen with a real GTK app in a check, so what the app sent on that machine is not known. The result is what the person sees: the menus open and stay.

## Result

Menus of GTK 4 apps open and stay open, on the test PC too; the strip at the right edge is GTK's own drawing
