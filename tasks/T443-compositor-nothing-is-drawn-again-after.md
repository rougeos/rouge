---
id: T443
title: Compositor: nothing is drawn again after the session was paused and resumed (console switch, sleep) on Nvidia
status: in-progress
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:39Z
---

## Goal

On the lab PC (Nvidia RTX 5080, the proprietary driver), our compositor draws nothing again after its session was paused and made active again. A switch to the text console and back is enough, and so is every sleep: the screen keeps the console's text, while the compositor's log says 'session active again' and its processes run.

Seen by the OS coordinator on 2026-12-22, on the published dev image at the older pin (16fe7d76):
- rouge-session start dev: the desktop draws (background, strip, Tasks and Demo).
- chvt 1, two seconds, chvt 8: the active console is tty8, the log has 'session paused: the screen and input are given back' then 'session active again', and the screen still shows tty1's text. A click changes nothing.
- rtcwake -m freeze -s 20: the machine sleeps and wakes (rc 0, success +1, the GPU answers), the screen shows the kernel's console lines.
- Restarting the session (rouge-session stop dev, start dev) brings the desktop back.

It is not the kernel: the same on 7.3.8 and on 7.4.0 with the same driver (620.85.02). Not tried: Mesa drivers (the VM tests have no console switch in G7), the newer pin 8af969d2.

Why it matters: after closing and opening a lid, or any sleep, a person would see a text console in place of their desktop. Pictures are under build/lab/shots (t363-74-after-sleep, t363-74-vt-switch, t363-738-vt-switch).

## Done when

- [ ] After a console switch and back, and after a sleep, the desktop is on the screen again on the lab PC under the Nvidia driver, read by a picture through the KVM
- [ ] A check of the session test (G group) switches console and back and judges the screen after, on the drivers the VM has

## Log

- 2026-12-22T06:39Z OS coordinator: the log around a pause and a resume on the lab PC (kernel 7.4.0, Nvidia 620.85.02, the older pin): 'session paused: the screen and input are given back', two seconds later 'session active again', then nothing for ten seconds: no warning, no error, no failed page flip, nothing from the kernel or the driver. No debug logging was on. Sent to the desktop coordinator and its agent
- 2026-12-22T06:39Z assigned: resume agent
- 2026-12-22T06:39Z started
