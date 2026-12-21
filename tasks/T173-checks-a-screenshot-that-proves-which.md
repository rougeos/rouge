---
id: T173
title: Checks: a screenshot that proves which frame it shows
status: done
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

Found on 2026-12-18 while a blur check failed in the workflow (T135): a screenshot taken through the inspect interface can show a frame older than the state the tree already reports, so a picture check compares the wrong frame on a slow runner.

Every picture check lives with idle-and-sleep waits because of it.

The fix proposed by the agent who found it: the screenshot request does the work itself.

## Done when

- [ ] The inspect interface's screenshot request (or a new present request) notes the last batch applied, asks the window for one more frame even with nothing damaged,
  - and answers only once a frame drawn after that batch has been presented, returning the frame's sequence number and the last batch it holds;
  - on Wayland it answers after the compositor's frame callback for that buffer (a small change in the renderer fork, handed to the coordinator as a patch)
- [ ] The test tools pass the returned numbers through, so that a check can prove which frame it compared; the blur and materials checks use it and lose their waits;
  - the time of the picture suites before and after is measured
- [ ] Nothing specific to the renderer in the inspect interface; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:51Z started
- 2026-12-18T07:51Z assigned: drag agent
- 2026-12-18T08:00Z Kit side written (kit/t173, not pushed):
  - inspect request `present` in the core (default: not supported)
  - and the Rune backend (present.rs: on the interface thread after every earlier batch, notes the last batch applied, queues Tx::after_presented, which forces a frame even with nothing changed; the frame hook names the frame; answers {frame, batch, shown: display|sent} or discarded). kitapp.screenshot presents first
  - and returns the answer (50 ms grace only when 'sent').
  - Remote: present answers in 1.3-2.1 ms, 'sent' with today's renderer; core inspect test passes.
  - Finding: the renderer already has the mechanism (Tx::after_presented with wp_presentation feedback) on its GPU path;
  - the CPU painter on Wayland never requests the feedback and completes on the next loop turn.
  - Fork patch written: request wp_presentation feedback before the CPU commit when something waits, wait on it in frame_host, rearm and register for on_frame_presented (2 files, +43 -2);
  - building kit against it on the local build machine.
- 2026-12-18T08:26Z Pushed kit/t173 (0e753927), run 50256637469. present op in core inspect (default error) and backend-rune (present.rs, Tx::after_presented, forced frame); kitapp.screenshot captures through it;
  - blur-keep waits for app quiet then a shown frame.
  - Fork patch kit/patches/rune/proposed/cpu-presentation-feedback.patch against f348435 (files identical at pin 94b58ee9): CPU path requests Wayland presentation feedback.
  - Local with patch: present answers display in 13-22 ms; prototypes behaviour 140 pass 0 fail twice; blur-keep 10 of 10 judged, also 3 of 3 on one core (35-37 s).
  - Remote without patch: present answers sent in 1-2 ms. settle() 0.3 s sleeps stay: they cover the app's reply, which present cannot see (tried: corners *-black failed).
- 2026-12-18T08:31Z Remote timing, prototypes behaviour (no fork patch, present answers sent): main 145.2 s and 143.9 s; with T173 139.2 s and 137.9 s, 140 pass 0 fail each, blur-keep 10 of 10 judged.
- 2026-12-18T08:46Z Merged origin/main (f62202a8).
  - Remote on the merged kit tree (run 20261218-084056-556f): build, unit suite, and behaviour parts prototypes, prototypes-settled and blur passed, 187 PASS, 0 FAIL, blur-keep 10 of 10 judged.
  - Pushed; workflow run 50259716177.
- 2026-12-18T08:47Z Coordinator: the fork patch read (it mirrors the GPU path's condition in render/submit.rs; every function it calls exists at the fork's tip) and applied to the fork as 950b7f0a4 on top of the shadow corner fix.
  - The pin moves with T168's branch.
- 2026-12-18T09:08Z Landed on main as e01c094f (signed) on run 50259716177, read by the coordinator (7 jobs and the macOS compile, green).
  - The Mac module is not rebuilt for it: the owner's canvas does not use the request; the next restart (T168's pin move) builds it in.
- 2026-12-18T11:41Z done

## Result

Landed with T168 (a451ef62): the pin moved to 950b7f0a, since moved again to 30d8d9a9.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
