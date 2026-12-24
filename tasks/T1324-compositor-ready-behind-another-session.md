---
id: T1324
title: Compositor: ready behind another session, the screen set up at the first switch
status: in-progress
owner: t1276-lock-signin
area: kit
created: 2026-12-24
updated: 2026-12-24T08:33Z
parent: T1276
---

## Goal

The compositor gets ready while another session has the screen, and sets the screen up when it first comes to the front.

A sign-in starts the person's desktop behind the sign-in screen, so that the screen goes from one to the other with nothing in between. The trial of 2026-12-24 showed that this does not work today: at its start the compositor asks the card to test its first setting, the card refuses because the session is not in front, and the compositor ends.

What has to wait for the front is the output alone. The renderer, the socket and the desktop's own programs can start before, if the trial on a real card says so.

## Done when

- [ ] Started behind another session, it says it is ready, and it stays
- [ ] At the switch its first frame is shown with no mode set and no refresh with neither picture, on a virtual card; the trial's file is the check
- [ ] Started in front, nothing changes: the first frame is as early as before
- [ ] A card that is missing or fails at the switch ends in words and not in a black screen
- [ ] A session's end (SIGHUP beside SIGTERM) leaves as SIGTERM does, and the session's id is told to the person's service manager
- [ ] Run once on the test PC, by the OS coordinator

## Log

- 2026-12-24T07:52Z The trial has run on a real card too. In front, every switch is clean: no refresh with neither picture and no mode set. Behind another session the card refuses already the making of the screen's buffers, so all of an output's setup waits for the front, not the first test alone. The first frame after a switch comes later there than on the runners: where that time goes is looked at in this task.
- 2026-12-24T07:53Z started
- 2026-12-24T08:03Z First form pushed on kit/t1324-ready-behind: behind another session the compositor makes its renderer and reads the screen; the output's buffers, its first test and the input devices wait for the front. The scene is the picture of the output's first commit, which was black. Not compiled yet: a hosted run builds it, main's version and three faults, and runs the trial on each.
- 2026-12-24T08:17Z First run read (gh-51541637814): it builds, and the trial says what it should.
  - Behind another session: READY after about 55 ms, and it stays. At the first switch its picture is on the card with no mode set and no refresh with neither picture, black counted too. Ten more switches the same, on two virtual cards.
  - In front: the first frame is as early as main's.
  - The three faults are seen: a mode set at the first frame, a black first frame, a start in front that waits.
  - One fault of ours found. The login service says that a session is in front just before it gives the card back, so a frame drawn at once can be refused; main hid that by opening the input devices first. If the other session ends at that moment, the screen stayed off. Now the compositor waits until the card is its own, and reads the screen's state again after a refused frame (5929df092). A second run checks it, with a fault build that does neither.
  - The part with the screen taken away tried the wrong card; it runs again too.
- 2026-12-24T08:33Z Two more runs read (gh-51543975325, gh-51545685706), on two virtual cards.
  - The repair holds: in five runs of this build the first's picture always came back when the second ended at the moment of the switch. Without the repair it stayed away in two runs of three.
  - One frame was refused all the same, as the second ended just then. The build recovered by itself, with a mode set.
  - With the screen taken away behind, the compositor ends 1.5 s after it comes to the front, with the reason as its last line and exit 1.
  - The temporary step on the runner is out of the branch again. The compositor's full check runs on 771a01394.
