---
id: T1795
title: Compositor: the light of Caps Lock on the keyboard
status: done
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-26T22:06Z
---

## Goal

The compositor never tells a keyboard to light its Caps Lock key. Read in the code on 2026-12-26 beside the keyboard's layout (T1774): the library says each change of the lights, and nothing of ours passes it on. It has not been tried on a machine.

The menu bar shows Caps Lock already. The key itself should say it too, as on every other computer, and most of all where a password is typed.

## Done when

- [x] Caps Lock lights its key on every connected keyboard, also on one connected later and after the layout changes; so does Num Lock where a keyboard has it
- [x] A check with a made-up keyboard device reads the light, seen red without the change

## Log

- 2026-12-26T21:23Z started
- 2026-12-26T21:23Z Built: udev keeps the keyboards, lights set at each change and as one is connected; test/lights-check.py and its step in the scanout job. Hosted jobs and one dispatched desktop run next.
- 2026-12-26T21:29Z Read whole (375189bc3): the lights go to every keyboard, one connected later and one without lights included, and stay over a change of layout. Accepted; it joins the next build when its runs are read.
- 2026-12-26T21:36Z Verified. Hosted jobs gh-52010639582 (arm64) and gh-52010645488 (x86_64): 461 unit tests, clippy clean, 227 checks, 0 failed. Scanout job of run 52010665856 (arm64): lights 8 PASS, 0 FAIL.
  - Both faults seen red: without the change of lights 7 cases fail; without the lights set as a keyboard is connected, the later keyboard stays dark (1 case).
- 2026-12-26T21:36Z checked: Caps Lock lights its key on every connected keyboard, also on one connected later and after the layout changes; so does Num Lock where a keyboard has it
- 2026-12-26T21:36Z checked: A check with a made-up keyboard device reads the light, seen red without the change
- 2026-12-26T22:06Z done

## Result

On main since 2026-12-26 (eed399c41). Caps Lock and Num Lock light their keys on every keyboard, also on one that is connected later. Checked with keyboards made in software; a real keyboard follows with the image.
