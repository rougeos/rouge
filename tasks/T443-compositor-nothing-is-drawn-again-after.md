---
id: T443
title: Compositor: nothing is drawn again after the session was paused and resumed (console switch, sleep) on Nvidia
status: in-progress
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:49Z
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
- 2026-12-22T06:45Z Resume agent: read our pause and resume path against Smithay's source at our pin (82b88fd), on the remote build machine.
  - What Smithay does at a resume: activate(false) re-reads the CRTC's state from the kernel and marks the next frame as a full one, so the first frame after it is never empty; a frame still pending inside Smithay is kept, and queue_frame then holds the new frame back instead of committing it.
  - What we do differently: resume() clears our own flip_pending without telling Smithay, and a queued frame arms no watchdog until something else asks for a frame. So a completion lost across the pause, on an idle desktop, leaves the screen as it was, with no line in the log. This is a defect of ours whatever the trial shows.
  - The session's flag is set before ActivateSession reaches us (libseat backend), so resume() cannot have returned at its first test.
  - Other silent cases not yet ruled out: the event loop blocked in the first frame after the resume (a fence wait or a blocking commit), or a frame committed and flipped that the driver does not show.
  - Next: a probe on the test PC with no new build (the control socket's frame counters at the pause and after it, and the DRM backend's debug lines), asked of the OS coordinator.
- 2026-12-22T06:46Z The agent read our resume against the library's source at our pin and found three silent paths that fit the log (two lines, then nothing).
  - Most likely, and a defect of ours in any case: a frame that was on its way when the pause came is never given up at the resume, so the first frame after it is held behind it and nothing reaches the screen; on an idle desktop no watchdog is armed to notice.
  - Second: the loop blocked in the first frame after the resume. Third: a frame flipped that the driver does not show.
  - Ruled out from the code: the resume returning early, an empty first frame, a failed draw (each of those would be logged).
  - A two-minute probe with no new build tells the three apart (the frame counters before, during and after, and whether the control socket answers); the OS coordinator runs it on the test PC. The fix for the first is being written; the coordinator agreed to it.
- 2026-12-22T06:49Z OS coordinator: the desktop agent's probe on the lab PC. The frame counters answer before the switch and during the pause (drawn 60, flips 60) and the control socket does not answer at all after the resume: the compositor's event loop is blocked. Its two threads sleep in a futex wait with no timeout, 0% CPU: a lock or a condition in user space, not a driver call. With the test compositor (Smithay's example at the same pin) the same switch brings the picture back, so the fault is in what ours does on the resume. No backtrace: the dev image has no debugger
- 2026-12-22T06:49Z The probe was run on the test PC by the OS coordinator: after the resume the compositor's control socket no longer answers, and its main thread waits for ever on a lock in its own process, not in the driver. The library's own example compositor resumes correctly on the same machine. So the fault is ours.
  - The coordinator's hypothesis, given to the agent to prove or refute: in the resume, the lock on the screens' manager is still held when the output's buffers are reset, which takes the same lock again; one thread waiting on itself. If so, no resume of ours has ever worked on any machine, and no check switches console to show it.
