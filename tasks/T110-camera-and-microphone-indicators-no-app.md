---
id: T110
title: Camera and microphone indicators: no app listens or watches unseen (D87)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T11:01Z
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
