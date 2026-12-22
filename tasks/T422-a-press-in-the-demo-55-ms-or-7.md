---
id: T422
title: A press in the demo: 55 ms or 7?
status: queued
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:16Z
---

## Goal

Find out whether a press in the demo really takes 55 ms to show.

From the weekly performance review (T389): one bench measures a click's round trip at 55 ms median (3.7 ms at its fastest), another measures a press reaching the tree in 6.7 ms. If the 55 ms is real it is three frames of delay on every click; if it is the probe's own path, the bench is wrong and says so nowhere.

Also one glide reading of 390 ms in the same review that nothing explains.

## Done when

- [ ] Which of the two measures what a person sees, shown by a trace of one press from the input event to the drawn frame; the bench corrected or the delay made a task with its cause.
- [ ] The unexplained glide reading reproduced or put down to the probe, with the evidence.
- [ ] Checked by the coordinator and on main.
