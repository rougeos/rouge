---
id: T110
title: Camera and microphone indicators: no app listens or watches unseen (D87)
status: in-progress
owner: t2424-accounts-reset
area: kit
created: 2026-12-18
updated: 2026-12-29T04:31Z
---

## Goal

D87 (owner, 2026-12-17): "We will also need camera/microphone indicators like on macOS. An app should never be able to silently listen without the user seeing it in some way."

First a design put to the owner (Q202):
- the indicator (on macOS, a dot in the menu bar while the microphone or the camera is in use, and the app's name in Control Center),
- where it sits in our menu bar (D80),
- that it names the app,
- that the desktop shows it and no app can cover or suppress it (also over a full-screen app),
- and whether the same covers screen recording and location.

How the system knows is the base system's: apps reach the camera and the microphone only through the system's media service and its permission prompts (the app model, spec 03), so the design is agreed with the OS coordinator.

For when the shell is built (D66); the design can come earlier.

## Done when

- [ ] A design put to the owner (Q202), agreed with the OS coordinator where it touches how apps reach devices.
- [ ] In the shell: the indicator shows within a frame or two of an app opening the microphone or the camera, names the app, stays over a full-screen app, and a check holds that no path to either device skips it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator."
  - The principle, its open question and the design put to the owner go to the OS coordinator (T114).
  - This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, the owner's answers on how the guarantees are kept, 2026-12-18): an app may open a device directly when it asked for that permission and the user allowed it.
  - For this task: the way back to the desktop must hold while an app reads input devices itself (T107), and the indicator's list comes from a base-system monitor that also watches the devices, not only from PipeWire;
  - screen recording and location get the same indicator (T110).
- 2026-12-23T11:01Z The owner, 2026-12-23, answering the review of Omarchy (T607), on always showing a state that lowers protection: "We had already planned system indicators for mic/camera and also screen recording and others, so yes, part of the same system." So this design covers screen recording and remote control too, in one place.
- 2026-12-28T22:18Z assigned: t2424-accounts-reset
- 2026-12-28T22:18Z The base can say now who uses the microphone (method Uses of com.rougeos.Permissions, in the twenty-third joint branch, T2299). So the sign can be built for the microphone; the camera, the screen and the place follow as the base names them.
  - A first version goes in as on macOS: an orange sign in the menu bar while something records, and who it is by name in its menu. The owner looks at it once it is there.
- 2026-12-28T22:18Z started
- 2026-12-28T22:18Z Started on kit/T110-microphone from kit/joint-67: the reader first.
- 2026-12-28T22:28Z Built on kit/T110-microphone (c8874a6503): the sign in the menu bar with its menu, its dot over a full-screen window, the locked screen's sign, canvas entry Desktop/Microphone, checks. Local types and Node checks pass. The behaviour and compositor checks run as a hosted job (gh-52399148155): not yet read.
- 2026-12-29T00:08Z kit/T110-microphone: the sign, its menu, the dot and the locked screen's sign are built; kit/joint-68 is merged in (f89067d39c). gh-52408770571: 116 checks pass, the faults put back are seen red but for the 'no service' check, which was repaired and is being run again (gh-52412740414). The merged head is being run (gh-52414084542). Not seen on a screen.
- 2026-12-29T00:35Z Handed in for the 68th: kit/T110-microphone f89067d39c, kit/joint-68 merged in.
  - Merged head: gh-52414084542, the compositor's dot step and clippy clean, menu bar and lock parts 122 pass and 1 fail (lock.no-menu-as-it-is-seen-again); the lock part three times more passed whole (gh-52415426298), as it did on kit/joint-68 alone (gh-52415448825).
  - The sign's checks were each seen red before the merge. Not seen on a screen; the canvas entries are not looked at; translations are drafts. No camera sign is built.
- 2026-12-29T00:36Z The microphone's sign is read by the coordinator and in the 68th joint tree. It shows something from the base image on that says who records (the base's twenty-third or later). The camera's sign is not built.
- 2026-12-29T01:18Z The first pictures of the real shell showed the dot always drawn: the compositor and its check took the surface's bare name, and the shell's has the app's id before it. Repaired on kit/T110-pictures, with the dot moved into the screen's corner and a check of the real bar over the real compositor. Run gh-52423999260 going; the coordinator joins it after that.
- 2026-12-29T01:25Z lock.the-microphones-sign-is-in-the-bar was red once on a hosted run (gh-52421836474): the sign not seen to be gone. Check changed on kit/T110-pictures (6867284982): the bar is kept once it stands still, the sign's own gray is looked for, and the pictures are kept. Six runs under load and a fault: gh-52424970703.
- 2026-12-29T01:26Z The part questions was red on a whole run since the bar asks who records on the same socket: its check now counts those calls apart (84f857cf6f); run with two faults: gh-52425053859.
- 2026-12-29T01:36Z gh-52423999260: the dot is drawn only over a full-screen window, in the corner, in the real shell and on both renderers; with the old rule put back both checks are red; parts desktop-program and menubar 96 pass. Pictures looked at.
- 2026-12-29T01:43Z gh-52425053859: part questions 50 pass; with questions asked while off, and with the bar's calls counted together again, it is red as expected.
- 2026-12-29T02:02Z gh-52424970703: the lock's sign check green in six runs under load, red with a sign that stays; a bar kept at once differed from the still one in four of six, which was the red line. Handed in: kit/T110-pictures 84f857cf6f.
- 2026-12-29T02:02Z The dot over a full-screen window and the two checks are read, the pictures of the real desktop looked at by the coordinator, and joined into the desktop's 68th build (branch head 84f857cf6f).
- 2026-12-29T04:17Z Landed with the desktop's 68th (fbf812412d). Nothing of this task is left on the author's side; its one open line beside it is the menu in the first picture after a rest, which is T2506's and not this task's.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
