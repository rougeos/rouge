---
id: T173
title: Checks: a screenshot that proves which frame it shows
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:51Z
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
