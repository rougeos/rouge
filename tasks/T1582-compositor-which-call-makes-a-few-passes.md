---
id: T1582
title: Compositor: which call makes a few passes long
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:20Z
parent: T1566
---

## Goal

On one of the two real machines a few of the desktop's passes take several times as long as all the others.

They come at even intervals, counted in passes. The time is inside the graphics library, on whichever call of ours is next, and not in our own code.

They are the reason why the slowest hundredth of the passes is so far from the rest (T1566). An ordinary pass is well inside its time.

First the call is named, by a build that times every call to the library. Then we see what we do too often: a picture, a frame's fence or a framebuffer made anew for each pass, for example.

## Done when

- [x] The call of the graphics library that takes the time in a slow pass is named, with how often it is made, on the real machine that shows it
- [x] What fills up or is cleaned up there is known as far as our own calls decide it, shown by a run in which fewer or more of those calls move the interval
- [x] What we can change is changed, or it is said why nothing of ours changes it

## Log

- 2026-12-26T05:42Z assigned: t1582-slow-pass
- 2026-12-26T05:43Z started
- 2026-12-26T05:48Z Plan accepted. A measuring build is on kit/t1582-calls-try (2f0e29544): every generated EGL and GLES function of the compositor's library is timed in a copy the job makes; first hosted job started.
- 2026-12-26T06:14Z The measuring build works on a hosted x86_64 runner (gh-51906612186, PASS: 0 failed; branch head b59b38bbd).
  - Pictures are the same to the byte as without the timing, with it off, on, and with uniforms and framebuffers kept.
  - A blur's calls, counted inside the blur: 157 (165 before the third cut took a step away).
  - A planted 2 ms uniform call in every 50th pass is named, 50 passes apart, and nothing else is.
  - Cost: about 60 ns a call, about 0.04 ms a pass on the software painter.
  - The pack is with the coordinator for a real machine.
- 2026-12-26T06:14Z The x86_64 measuring build is proven on a hosted runner and with the OS coordinator, for one of the two real machines. Read by the coordinator (gh-51906612186): the pictures are the normal build's to the byte, a planted slow call is named at its interval and nothing else is, and the timing costs about 0.04 ms a pass.
  - It doubles or leaves out one kind of call in each run, so that the count that stays the same between two long passes shows itself.
- 2026-12-26T06:24Z The same build passes on aarch64 (gh-51907774712, PASS: 0 failed, with one check more: a picture that differs is seen to differ). Waiting for a run on a real machine.
- 2026-12-26T06:29Z The long call comes where a pass hands its work to the card, after a set number of such hand-overs, whatever else the pass does.
  - Shown on a real machine: more or fewer of those calls move how often it comes; more draws and settings do not.
  - A second measuring build, to see which of our calls can go, is proposed.
- 2026-12-26T06:29Z checked: The call of the graphics library that takes the time in a slow pass is named, with how often it is made, on the real machine that shows it
- 2026-12-26T06:29Z checked: What fills up or is cleaned up there is known as far as our own calls decide it, shown by a run in which fewer or more of those calls move the interval
- 2026-12-26T07:05Z A second measuring pack is with the coordinators for a real machine (x86_64; hosted check gh-51911469391, PASS: 0 failed). aarch64 is building.
- 2026-12-26T07:13Z Read on a real machine: one of our own calls, made at each step of a blur, is among those counted, and another call that does the same job is not. With it in place of the first, the long pass comes about half as often in the trial's scene, and the picture is unchanged in the hosted check. A change to the blur is proposed.
- 2026-12-26T07:24Z The blur's filter now clears each step's picture in place of the call that was counted (kit/t1582-clear), with the pictures the same to the byte, and the finding is written up in the compositor's frame-cost document.
  - Accepted by the coordinator and in the next build's branch.
  - The task stays open until the build is on main and a session is read.
- 2026-12-26T07:25Z assigned: kit-coordinator
- 2026-12-26T07:43Z The replacement of the call costs nothing on the second real machine either: its passes are as fast as before or a little faster, and it never had the slow ones. It is in the next build.
- 2026-12-26T08:44Z checked: What we can change is changed, or it is said why nothing of ours changes it
- 2026-12-26T08:44Z The change is on main in 89eb78483: a step of the blur clears its picture where it told the library to forget it; kit run 51917766697 and desktop run 51917092449, read job by job.
  - The task stays open until a session on a real machine is read with it.
- 2026-12-26T17:19Z done
- 2026-12-26T17:20Z Correction to the result: about half as often is what the trial with one window showed. In the real session, with several windows and the desktop's own pieces, the long pass comes much more often than in that trial, and nothing shows how often it came there before the change. The rest stands.
- 2026-12-26T17:20Z done

## Result

The long passes are explained, and what we could change is changed and on main since 89eb78483. A real session on one of the two real machines was read with it on 2026-12-26.

- A long pass still comes there, at a fixed interval, as the graphics library cleans up after a set number of hand-overs to the card. It comes about half as often as before.
- Nothing waits in it: it is work of the processor, on its fast and its slow cores alike.
- What makes it rarer still is fewer hand-overs in a pass. That goes on in T1566, with the steps that several windows share (T1590).

The long passes are explained, and what we could change is changed and on main since 89eb78483. A real session on one of the two real machines was read with it on 2026-12-26.

- A long pass comes at a fixed interval, as the graphics library cleans up after a set number of hand-overs to the card. Nothing waits in it: it is work of the processor, on its fast and its slow cores alike.
- In the trial with one window the change makes it come about half as often.
- In a real session, with several windows and the desktop's own pieces, it comes much more often than in that trial, and nothing shows how often it came there before the change.
- So the next step is to count the hand-overs in a session, by the step that makes them, and then to make fewer. That goes on in T1566.
