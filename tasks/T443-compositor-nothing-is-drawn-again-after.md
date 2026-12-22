---
id: T443
title: Compositor: nothing is drawn again after the session was paused and resumed (console switch, sleep) on Nvidia
status: done
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T09:55Z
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

- [x] After a console switch and back, and after a sleep, the desktop is on the screen again on the lab PC under the Nvidia driver, read by a picture through the KVM
- [x] A check of the session test (G group) switches console and back and judges the screen after, on the drivers the VM has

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
- 2026-12-22T06:51Z Resume agent: the cause is found, and it is ours, on every driver.
  - The OS coordinator's probe: frame counters unchanged through the pause (no flip in flight), then no answer from the control socket after the return. The main thread waits for ever on a lock in user space. Anvil at the same Smithay pin comes back on the same PC.
  - Our resume() matched on the result of the output manager's lock() and called reset_buffers() on the output inside that match. lock() holds the write side of the lock that every output call takes for reading (read in Smithay's source at our pin), so the compositor blocked itself at every return of the session.
  - The fix is on kit/t443-resume (00b742ec, merged with main): the lock ends before any output call, and udev.rs states the rule.
  - In the same change: a frame in flight is dropped with the pause, in Smithay too; the flip watchdog is armed at each queue, not only at the next frame asked for; and one line at the return saying what was done and whether the kernel's state of the screen still matches ours, then one when the first frame is queued and one when it is on the screen.
  - Unit tests cover the state kept across a pause. The deadlock itself cannot be checked without a DRM device: the CI containers and the remote build machine have none, and the remote has no KVM for a VM. The session test's console switch in the VM would catch it.
- 2026-12-22T06:52Z Confirmed from the library's source: at the session's return the compositor holds the lock on the screens' manager while it resets the output's buffers, which takes the same lock again. The main thread waits on itself for ever.
  - It depends on no driver: every return of the session (a console switch and back, a sleep and wake) blocks the compositor on any machine, the laptop included, until the session is restarted. No resume of ours has ever worked.
  - The fix is on the branch (head 62d9c31e): the lock is released before the reset; a frame on its way when the pause comes is dropped with the pause; the return and its first frame are each said in the log. A rule is written in the file: no call on an output while the manager's lock is held.
  - What cannot be checked without a real display device: the deadlock itself. The check that catches it is a console switch in the image's session test, proposed to the OS coordinator; it should fail on main's build as it stands.
- 2026-12-22T06:53Z OS coordinator: the cause is found by the desktop's agent from the probe: at the session's return the compositor takes a lock it already holds, on any driver and any machine. The console-switch step for the session test (G7) is briefed to the desktop's image agent: it lands in one commit with the pin that holds the fix, after being seen red once on today's pin; it judges the control socket, the frame counters, and QEMU's picture of the screen itself. Sleep in a VM is left out of the first version. My reading on the lab PC (console switch and a real sleep) follows when that pin is in main's published image
- 2026-12-22T06:53Z started
- 2026-12-22T06:58Z t257-image: the console-switch step written in G7 (os/tests/integrity.py), on base/kit-resume, as the OS coordinator briefed.
  - Pushed 804ab8a7 with [integrity:graphics] on today's pin 8af969d2, to be seen red first: run 50995311478.
  - The pin with the fix moves in the next commit, then a full run for the merge.
- 2026-12-22T07:02Z Resume agent: desktop run 50994566557 on kit/t443-resume at 4ba224d4 (the fix, merged with main, plus a rename) is green, read line by line.
  - Unit tests: 70 passed, among them the four new ones in udev.rs.
  - Clippy with warnings as errors: finished clean.
  - Headless check: the four parts ran 21, 21, 18 and 19 of the 79 steps, each 'PASS: 0 failed'; no FAIL or UNJUDGED line.
  - Not verified here: the return itself, which needs a DRM session. The session test's console-switch step (G7, written by t257-image on base/kit-resume, shown red first on today's pin) is the proof before the merge; the test PC and the laptop confirm after the pin with the fix is in the published image, as the OS coordinator decided.
- 2026-12-22T07:03Z The fix is on main as aa58988a, from head 4ba224d4 on desktop run 50994566557, read by the coordinator: 70 unit tests pass with the four new ones, the four headless parts report 0 failed, and no check is unjudged.
  - Not verified yet: an actual return on a display device. No check of ours had one until now.
  - The proof in order: the console-switch step in the image's session test, shown red on the old pin and then run on this one (the image agent, on its branch); then a console switch and a sleep on the test PC and on the laptop, once their images hold this pin.
- 2026-12-22T07:38Z t257-image: the console-switch step read red on 8af969d2 (run 50995311478); all five checks failed as the fault predicts.
  - The control socket timed out after the switch.
  - The scanout was 99% near black: the console.
  - The journal had 'session active again' but no 'session taken back'.
  - Then 1460afb8: the five pins at aa58988a (the fix), and G7's Japanese field clicked only in a placed window. Full run 51002066856.
- 2026-12-22T07:39Z Resume agent: the session test's console-switch step, read red on the old pin by its author (run 50995311478, the image at 8af969d2). All five checks are false, as the fault predicts.
  - The control socket timed out after the switch.
  - The scanout dump is 99.2% near black: the console.
  - The journal has 'session active again' and no 'session taken back'.
  - So the VM with virtio-gpu shows the same fault as the Nvidia PC. The full run with the fix's pin (aa58988a) is 51002066856, in progress.
- 2026-12-22T08:31Z t257-image: the console-switch step passes in the VM with the fix's pin aa58988a. Run 51002066856, every job green, G7 all checks.
  - The control socket answered in 0.3 s after the switch; the scanout matched G7-opened exactly (mean difference 0.0, 0% near black).
  - The journal has 'session taken back' and 'the first frame after the session's return is on the screen, 14 ms after it', and no page flip lost.
  - The step adds 13 s to G7, written in os/docs/ci.md. Ready for the OS coordinator's merge.
- 2026-12-22T08:32Z OS coordinator: the image branch's full run is read (51002066856 on 1460afb8: every job green, 52.4 min; G7 passes with the five console-switch checks true in the job's own log; the earlier run on the old pin failed on the graphics job, as it had to). Merged to main with the pin aa58988a. Next: main's run, then a console switch and a real sleep on the lab PC
- 2026-12-22T08:32Z The image's full run with the resume fix's pin passed: run 51002066856 on base/kit-resume 1460afb8, 37 jobs, none not green (read by the coordinator).
  - G7's console switch on the fixed pin, as the image agent reports and the kept results show: the control socket answers 0.3 s after the return; the frame count grows; the picture before and after is the same; what is on screen is the desktop, 0% near black (99% on the old pin); the journal says 'session taken back' and 'the first frame after the session's return is on the screen, 14 ms after it', with no page flip lost.
  - The coordinator looked at G7's picture after the return: the desktop whole, five windows and the strip.
  - Told to the OS coordinator as checked and ready to merge. Still not verified: a real display. The lab machine (a console switch, then sleep) and the laptop are next; the task stays open until one of them has shown it.
- 2026-12-22T08:33Z Resume agent: the session test's console-switch step is green with the fix, read by its author. Image run 51002066856 on base/kit-resume pins aa58988a; every job passed.
  - The control socket answered in 0.3 s after the return. drawn and flips each grew by the one frame drawn on return.
  - The socket's picture is unchanged in 393 still areas.
  - The scanout dump matches the earlier one (mean difference 0.0, 0% near black; the red run had 124.8 and 99%).
  - The journal has the fix's lines in order: 'session taken back: ... the kernel's state of Virtual-1 is ours: the first frame is a page flip', then the first frame queued 8 ms after the return and on the screen 14 ms after it. No 'page flip lost'.
  - The step is not on main until the OS coordinator merges base/kit-resume. The test PC and the laptop confirm once main's published image holds the pin.
- 2026-12-22T08:33Z t257-image: base/kit-resume merged to main as bc56c706 by the OS coordinator (pins aa58988a; G7's console switch in every build).
- 2026-12-22T08:34Z base/kit-resume is merged into main by the OS coordinator as bc56c706 (the desktop's elements at aa58988a; G7's console switch in every build). The published image holds it in about two hours; the lab machine's console switch and sleep follow.
- 2026-12-22T08:57Z Proof on a real display, from the Mac coordinator (2026-12-22T08:55Z; relayed, not read by the kit coordinator): on the laptop, with the trial compositor built from main at 152a5462, a console switch away and back two seconds later passes. The journal's own lines: 'session paused: the screen and input are given back', 'session active again', 'session taken back: input resumed, the screen activated, every buffer drawn again; … the first frame is a page flip', 'the first frame after the session's return is on the screen, 13 ms after it'. Frames went on, none overdue, and a picture read back whole.
  - Not tried there yet: sleep and wake (a lid close). The Mac coordinator has been asked for it.
  - Still to come on the lab machine under the vendor's driver: the OS coordinator's console switch and sleep, on the published image with pin aa58988a.
- 2026-12-22T08:58Z Sleep on the laptop will not be tried for now (Mac coordinator, 2026-12-22T08:58Z): the laptop runs our system from outside its own disk, and a suspend would take that disk away from under the running system. Recorded: console switch proven on the laptop's real display, sleep not tried there. Real sleep and wake is the lab machine's to show first (OS coordinator), on the published image with pin aa58988a.
- 2026-12-22T09:54Z OS coordinator, on the lab PC (RTX 5080, Nvidia's driver, kernel 7.4.0) from main's published image of bc56c706 (run 51011698480 read: every job green), with the desktop running:
  - console switch (chvt 1, 2 s, back): the journal has 'session paused', 'session active again', 'session taken back', and the first frame on the screen 5 ms after the return; the KVM's picture shows the desktop whole (background, strip, Tasks, Demo).
  - real sleep (rtcwake -m freeze -s 20, s2idle): rc 0; the same lines after 'PM: suspend exit', first frame on the screen 1 ms after the return; the KVM's picture shows the desktop whole; no failed unit.
  - Before the fix the same two steps left the console's text on the screen until the session was restarted. Pictures kept locally (build/lab/shots/t443-fixed-*)
- 2026-12-22T09:54Z t257-image: main's run on bc56c706 is read green by the OS coordinator; the published dev image holds the fix (pin aa58988a).
  - On the lab PC (Nvidia): after a console switch, the first frame was on the screen 5 ms after the return.
  - After a real 20 s sleep, it was there 1 ms after the return.
  - base/kit-resume is deleted.
- 2026-12-22T09:55Z checked: After a console switch and back, and after a sleep, the desktop is on the screen again on the lab PC under the Nvidia driver, read by a picture through the KVM
- 2026-12-22T09:55Z checked: A check of the session test (G group) switches console and back and judges the screen after, on the drivers the VM has
- 2026-12-22T09:55Z done

## Result

After a console switch and after a real sleep, the desktop is back on the screen on a real machine under the vendor's driver.

Seen by the OS coordinator on the lab machine through the KVM's picture, from main's published image (2026-12-22): the first frame is on the screen 5 ms after a console switch back, and 1 ms after waking from a 20-second sleep; no unit failed. Before the fix both left the console's text on the screen until the session was restarted.

Also proven on the laptop's own display by the Mac coordinator (console switch; sleep is not tried there, since the laptop runs our system from outside its own disk).

The session test of every image build now switches console and back and judges the screen after (13 s more).
