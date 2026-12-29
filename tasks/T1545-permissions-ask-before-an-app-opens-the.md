---
id: T1545
title: Permissions: ask before an app opens the camera directly, instead of never allowing it
status: in-progress
owner: t1545-camera
area: os
created: 2026-12-25
updated: 2026-12-29T11:06Z
blocked: The system's own question about the camera (fourth step of T1733). The rule is decided (D439) and the design is written.
parent: T277
---

## Goal

An app that opens the camera directly, and does not know the camera portal, should not be shut out for good: the person is asked, and a yes gives it the camera and nothing else.

A wish of the owner's, passed on by the Flatpak coordinator on 2026-12-25 and not in the owner's own words here. The two directions named in it:
- the system notices when such an app opens a camera, and asks then;
- the app's package says which kinds of device it wants out of "all devices", where the app has no portal support.

Where it stands today: a package that asks for all devices gets the graphics card only (D184, D190). Cameras go through their portal, which asks each time.

This is a reading and a design first. A device given to an app is the owner's ruling, one kind at a time (D184).

## Choice

You asked whether the system could hold the app at the moment it opens the camera, and give it an error on a no. Shall we do it that way?

Yes, that is possible, and no stand-in camera is needed for it. We tried it: the app waits while the question is open, and gets an error on a no.

- What it cannot do: once an app has the camera open, the system cannot take it away while the app runs. So when you take your yes back, the app has to be closed, after a word to you. iPhones do it like this too.
- The menu bar would show that the app has the camera until it closes the camera or ends. That part is not tried yet.
- It takes a small service of ours and a change to Flatpak. The stand-in camera would need those and a driver from outside the kernel too.

It is only for the few apps that cannot ask the modern way, such as Telegram, Zoom and Kdenlive. It would come after our own camera question works, which the desktop is building.

1. Yes, hold the app until the answer; taking the yes back closes the app (Recommended)
2. Nothing for these apps for now
3. The stand-in camera, so that a yes can be taken back without closing the app

Lean: 1

## Answer

- 2026-12-27T02:58Z option 1: Yes, hold the app until the answer; taking the yes back closes the app (Recommended)

## Done when

- [x] Counted: how many Flathub apps ask for all devices, and which kind of device each of the most used ones is after (camera, game controller, serial port, security key)
- [x] The ways to ask at the moment of opening compared on our kernel and Flatpak, each tried small: what the app sees while the question is open, what a no looks like to it, and what happens when the yes is taken back while the camera runs
- [x] How a package names the device kinds it wants, without a change that only our Flatpak understands if there is a way around it
- [ ] The camera's sign in the menu bar (T110) shows such an app like any other
- [x] The owner has the choice, with a recommendation

## Log

- 2026-12-25T11:01Z assigned: t1545-camera
- 2026-12-25T11:01Z started
- 2026-12-25T11:03Z Counted from the stored Flathub metadata (x86_64): 811 of 4224 apps ask for all devices, 46 for input, 2 for usb. Sorted the 60 most installed of them by the device each is after (a judgment, not a test).
- 2026-12-25T11:17Z Trials in a VM of our image (kernel 7.4): seccomp can hold an open and answer it; fanotify permission events never fire for a device node; a CUSE device refuses mmap; a node can be bound into a running sandbox, but an open file outlives taking it back. Read: our runtime's PipeWire is built without the V4L2 shim. Next: try a loopback camera in a throwaway Fedora VM.
- 2026-12-25T11:26Z Reading and design done and handed to the coordinator. Recommendation: a stand-in camera per app (a loopback device), black until the person says yes; tried in part in a throwaway Fedora VM. Not tried: that module on our 7.4 image, a PipeWire feed, a real app or camera. Two questions for the owner are written. Nothing built into the image, nothing pushed.
- 2026-12-25T11:32Z Checked the 20 camera apps of the top 60 for the camera portal: on by itself in 1, can be switched on by a system setting in 10, by the person or a launch argument in 2, not there or not found in 7. Recommendation changed: do not build the stand-in camera now. One question for the owner is left.
- 2026-12-25T11:32Z checked: Counted: how many Flathub apps ask for all devices, and which kind of device each of the most used ones is after (camera, game controller, serial port, security key)
- 2026-12-25T11:32Z checked: The ways to ask at the moment of opening compared on our kernel and Flatpak, each tried small: what the app sees while the question is open, what a no looks like to it, and what happens when the yes is taken back while the camera runs
- 2026-12-25T11:32Z checked: How a package names the device kinds it wants, without a change that only our Flatpak understands if there is a way around it
- 2026-12-25T11:32Z The reading and design are accepted by the OS coordinator. Of 4,224 Flathub apps, 811 ask for all devices. Among the 60 most installed of those, the camera is the main reason for 16, with 40 % of the installs.
  - Most of these can ask the modern way already and have it switched off: Firefox and the browsers built on Chromium among them. With settings that the system writes for them, about 31 of the 40 points are covered. For 21 of them the switch was read in the source; for the rest its effect is not yet seen.
  - A stand-in camera, black until the yes, was tried and works. It needs a driver from outside the kernel, a small service of the system and a change to Flatpak, and would add 5 to 9 points.
  - Ruled out by trials: holding the app's opening of the camera until the answer. The app then keeps the camera after the yes is taken back.
  - First of all comes our own camera portal (the desktop's part).
- 2026-12-25T11:32Z asked: What about apps that open the camera directly and cannot ask the modern way? Most apps that want a camera can ask you through the system: you get a question, a sign in the menu bar, and you can take the yes back at any time. Many have this switched off, the big browsers and Discord among them. We would switch it on for them with settings of ours, app by app. That leaves a few. Among the most used: Telegram, Zoom and Kdenlive, and OBS until the person picks the right source. Together they are about a tenth of the installs of the most used apps that ask for all devices. A stand-in camera would cover them. The app sees a camera that stays black until you say yes, and goes black again when you take the yes back. I have had it tried and it works. Its price is a driver that does not come with the Linux kernel, which we would build and keep working with every new kernel, and a change to Flatpak. Nothing is built before our own camera question exists, which the desktop is still building. (1: Nothing for now: switch on the modern way where an app has it, and look again when the camera question works (Recommended); 2: Build the stand-in camera after that, so that these apps work too; 3: Give them the real camera after a yes. The app can then go on seeing until it is closed, even if you take the yes back, and the menu bar cannot show it)
- 2026-12-26T12:00Z answered: Question: do we need a proxy camera? Couldn't we block on the camera file until the user gives permission, and return an error if the permission is false?
- 2026-12-26T12:05Z asked: You asked whether the system could hold the app at the moment it opens the camera, and give it an error on a no. Shall we do it that way? Yes, that is possible, and no stand-in camera is needed for it. We tried it: the app waits while the question is open, and gets an error on a no. - What it cannot do: once an app has the camera open, the system cannot take it away while the app runs. So when you take your yes back, the app has to be closed, after a word to you. iPhones do it like this too. - The menu bar would show that the app has the camera until it closes the camera or ends. That part is not tried yet. - It takes a small service of ours and a change to Flatpak. The stand-in camera would need those and a driver from outside the kernel too. It is only for the few apps that cannot ask the modern way, such as Telegram, Zoom and Kdenlive. It would come after our own camera question works, which the desktop is building. (1: Yes, hold the app until the answer; taking the yes back closes the app (Recommended); 2: Nothing for these apps for now; 3: The stand-in camera, so that a yes can be taken back without closing the app)
- 2026-12-27T02:58Z answered: option 1 (Yes, hold the app until the answer; taking the yes back closes the app (Recommended))
- 2026-12-27T02:59Z checked: The owner has the choice, with a recommendation
- 2026-12-27T02:59Z The owner's choice is recorded as D439: such an app is held until the person answers, and closed when the yes is taken back.
  - It waits for the system's own camera question, the fourth step of T1733, and for the settings that switch the modern way on in the apps that have it.
- 2026-12-27T04:39Z blocked: The system's own question about the camera (fourth step of T1733). The rule is decided (D439) and the design is written.
- 2026-12-29T10:33Z started
- 2026-12-29T10:57Z The base's first part is written and tested on a work branch, in no image: an app that opens the camera waits for an answer, gets an error on a no or with no answer, gets the camera alone on a yes, and is closed when the yes is taken back. The answer and the camera are stand-ins in the test.
- 2026-12-29T10:57Z Still missing: the question in the service that asks, the word camera among the answers, our change to Flatpak, the desktop's words and sign, and a test on an image with a real video device.
- 2026-12-29T11:06Z The base's first part is written and tried on Linux: an app that opens the camera waits until the person has answered. Not in an image yet; both outside readers see it first.
