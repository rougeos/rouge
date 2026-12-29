---
id: T2540
title: First-launch permission dialog: translucent material, movable window, and clearer permission wording
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
preview: canvas kit/t2540-first-start: App’s first dialog
priority: high
---

## Goal

Owner feedback from testing Station01 (2026-12-28) on the first-launch app permission dialog (T1734):

1. Clarity / copy options (put in owner's inbox): 'It's not clear that it's about the app's permission. Let's have a task in my inbox with options.' Draft clear wording/framing options (passed through a fresh cold-reader per agents/coordinators.md) and ask in the owner's inbox with tools/task ask.
2. Movable window: make the first-launch permission dialog window movable by dragging.
3. Translucent material: render the dialog with our translucent/frosted material (with blur behind it).

## Choice

Which words should make it clear that the dialog at an app's first start is about the app's permissions?

You said on the test PC that this is not clear. Today the title is "Open This App?". Below it come the app's name and where it is from, and then a list of switches with no heading: "See and change files in your folders", "Record sound with the microphone", "Send you notifications".

Each choice below changes the title, or adds one line, or both. The switches stay as they are, and so do the two buttons: "Open" opens the app with what is switched on, and "Don't Open" closes the dialog without starting it.

Someone who had never seen the dialog read all three, and found the second the clearest: the words stand right above the switches. In the first, the title still asks about opening, not about permissions. In the third, the added line stands further away from the switches.

Being done in any case: the dialog can be dragged, and it gets the see-through material with the blur behind it.

1. Title "Open This App?", as today, and right above the switches: "This app asks for permission to:"
2. Title "Choose This App’s Permissions", and right above the switches: "Allow this app to:"
3. Title "App Permissions", and between the app’s details and the switches: "Choose what this app is allowed to do."

Lean: 2

## Answer

- 2026-12-29T06:45Z option 1: Title "Open This App?", as today, and right above the switches: "This app asks for permission to:"; I'm not sure dialog titles should be a question. What does macOS do as convention for their dialogs? It could just be "Open New App", and then "App permissions:" as section title.

## Done when

- [x] Cold-read question with concrete wording/framing options for the permission dialog is placed in the owner's inbox (tools/task ask) and answered
- [ ] The first-launch permission dialog window is movable by dragging
- [ ] The dialog uses the translucent/frosted material with blur behind it
- [ ] Updated dialog verified in tests and on the desktop

## Log

- 2026-12-29T04:46Z assigned: t2540-first-start
- 2026-12-29T04:46Z asked: Which words should make it clear that the dialog at an app's first start is about the app's permissions? You said on the test PC that this is not clear. Today the title is "Open This App?". Below it come the app's name and where it is from, and then a list of switches with no heading: "See and change files in your folders", "Record sound with the microphone", "Send you notifications". Each choice below changes the title, or adds one line, or both. The switches stay as they are, and so do the two buttons: "Open" opens the app with what is switched on, and "Don't Open" closes the dialog without starting it. Someone who had never seen the dialog read all three, and found the second the clearest: the words stand right above the switches. In the first, the title still asks about opening, not about permissions. In the third, the added line stands further away from the switches. Being done in any case: the dialog can be dragged, and it gets the see-through material with the blur behind it. (1: Title "Open This App?", as today, and right above the switches: "This app asks for permission to:"; 2: Title "Choose This App’s Permissions", and right above the switches: "Allow this app to:"; 3: Title "App Permissions", and between the app’s details and the switches: "Choose what this app is allowed to do.")
- 2026-12-29T04:46Z started
- 2026-12-29T04:48Z preview: canvas kit/t2540-first-start: App’s first dialog
- 2026-12-29T04:56Z Branch 4e6050543f: the card has the material; it is moved by its empty parts (the compositor moves it). The canvas entry draws as before. Hosted runs started on both processors.
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:03Z Material and moving done at 74b26ac154, checked on arm64 and x86_64 (gh-52456380998, gh-52456399180, gh-52459841075, gh-52459859193). Three faults seen red. The canvas entry's Words choice is unchanged since the first push but for the card's new move prop. Reported to kit-coordinator for landing; the words wait for the owner.
- 2026-12-29T06:08Z Read and joined into kit/joint-70: the card can be moved, is frosted, and a press that moves it never answers.
  - Left: on some screen sizes the card stands on half a point and is without the wallpaper's tint (a task of its own). The words wait for the owner's answer.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T06:45Z answered: option 1 (Title "Open This App?", as today, and right above the switches: "This app asks for permission to:"); I'm not sure dialog titles should be a question. What does macOS do as convention for their dialogs? It could just be "Open New App", and then "App permissions:" as section title.
- 2026-12-29T06:49Z The owner chose the words: the title "Open New App", and "App permissions:" over the switches. They are on kit/joint-70, with drafts in seven languages.
  - On the owner's question about macOS: its alerts do ask questions where a choice is to be confirmed ("Do you want to keep this new document?", "Are you sure you want to shut down your computer now?"), and its requests for a permission are statements (an app "would like to access the camera"). The title here is a statement now, as that of the card for a new version is ("This App Asks for More").
- 2026-12-29T06:49Z checked: Cold-read question with concrete wording/framing options for the permission dialog is placed in the owner's inbox (tools/task ask) and answered
- 2026-12-29T06:49Z assigned: kit-coordinator
- 2026-12-29T07:16Z The dialog with the owner's words was drawn on hosted machines over light and dark windows, in both appearances, and looked at: "Open New App", then "App permissions:" above the rows. All 58 checks of the dialogs passed on the joined tree of the 70th build.
- 2026-12-29T09:52Z On main with the 70th build (321a7949e8), green in its checks. It stays open until it is seen on the test PC with image 26.
