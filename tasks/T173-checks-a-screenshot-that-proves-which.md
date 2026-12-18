---
id: T173
title: Checks: a screenshot that proves which frame it shows
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:00Z
---

## Goal

Found on 2026-12-18 while a blur check failed in the workflow (T135): a screenshot taken through the inspect interface can show a frame older than the state the tree already reports, so a picture check compares the wrong frame on a slow runner. Every picture check lives with idle-and-sleep waits because of it. The fix proposed by the agent who found it: the screenshot request does the work itself.

## Done when

- [ ] The inspect interface's screenshot request (or a new present request) notes the last batch applied, asks the window for one more frame even with nothing damaged, and answers only once a frame drawn after that batch has been presented, returning the frame's sequence number and the last batch it holds; on Wayland it answers after the compositor's frame callback for that buffer (a small change in the renderer fork, handed to the coordinator as a patch)
- [ ] The test tools pass the returned numbers through, so that a check can prove which frame it compared; the blur and materials checks use it and lose their waits; the time of the picture suites before and after is measured
- [ ] Nothing specific to the renderer in the inspect interface; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:51Z started
- 2026-12-18T07:51Z assigned: drag agent
- 2026-12-18T08:00Z Kit side written (kit/t173, not pushed): inspect request `present` in the core (default: not supported) and the Rune backend (present.rs: on the interface thread after every earlier batch, notes the last batch applied, queues Tx::after_presented, which forces a frame even with nothing changed; the frame hook names the frame; answers {frame, batch, shown: display|sent} or discarded). kitapp.screenshot presents first and returns the answer (50 ms grace only when 'sent'). Remote: present answers in 1.3-2.1 ms, 'sent' with today's renderer; core inspect test passes. Finding: the renderer already has the mechanism (Tx::after_presented with wp_presentation feedback) on its GPU path; the CPU painter on Wayland never requests the feedback and completes on the next loop turn. Fork patch written: request wp_presentation feedback before the CPU commit when something waits, wait on it in frame_host, rearm and register for on_frame_presented (2 files, +43 -2); building kit against it on the local build machine.
