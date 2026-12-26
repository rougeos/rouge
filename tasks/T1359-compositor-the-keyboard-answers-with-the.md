---
id: T1359
title: Compositor: the keyboard answers with the first picture after a switch
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T19:37Z
parent: T1324
---

## Goal

When a session comes to the front, its picture is now shown first and its input devices are opened after it (T1324). Until they are open, a key pressed is lost.

It is no later than before, but now it can be seen: the first letter somebody types on the sign-in screen can go missing.

Behind T1306, the sign-in screen's unit (agreed with the OS coordinator). First the measurement: which call in opening and closing a device takes the time.

An idea to judge then: open the keyboards first, the other devices one at a time between frames, and close them away from the main loop. The input library gives no order when it finds the devices itself, so we would hand it each one, and follow plugging and unplugging ourselves.

## Done when

- [ ] What is slow in opening and closing an input device is measured on a real card's machine, by the OS coordinator, before anything is built
- [ ] The keyboard answers no later than the first picture when a session comes to the front
- [ ] A switch back within 0.3 s does not wait for the devices of the switch before
- [ ] A keyboard plugged in or pulled out at any moment is still followed

## Log

- 2026-12-24T19:37Z Kit coordinator: one more thing for the first real switch: hold a mouse button, go to the other session, let go there and come back. By the input library's source and ours the button is let go as the session pauses (T1494), but nobody has seen it with a real mouse.
