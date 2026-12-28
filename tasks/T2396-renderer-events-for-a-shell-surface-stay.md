---
id: T2396
title: Renderer: events for a shell surface stay unread until something else wakes the program
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T14:17Z
---

## Goal

On Linux a program of the desktop sometimes leaves what the compositor sent to one of its shell surfaces unread, until something else wakes it. In the logs that was about 450 ms, and it ended only because the check asked the program something.

What a person can see of it today: on a screen lower than 680 points the launcher comes a moment late at its key. The panel asks again for its height each time it closes, the answer is left unread, and it draws nothing until it has it.

Proven, by a trial with the display's messages written down (gh-52310211591, 1200x800 at scale 1.25):

- In 2 of 3 sessions one read was late, by 432 and by 456 ms. All other reads of the three logs (166 frame callbacks) were at most 21 ms late.
- Both late ones came right after a picture was handed over: the program read the display 70 to 90 microseconds after that, and its messages for the connection itself were handled, but those for the surface were not.
- In one of the two the message left unread was the answer about the size. The next picture of the launcher was then empty.
- It happens without the dock too. With the dock the check launcher.right-at-another-scale is red 3 of 3, without it green 3 of 3.

Not proven:

- Where the wake-up is lost. By reading, two places could lose it: the loop's last look for messages before it sleeps (window/wayland_wake.rs), and the loop's own read (unix/wayland/event_loop.rs in rune-window).
- Whether a window of an app can have it too. Popups, blur and the clipboard have queues of their own in the same code.

## Done when

- [ ] The place where the wake-up is lost is named, with a trace that shows it
- [ ] What else it can reach is told: every kind of surface that has its own queue in the renderer
- [ ] Repaired in our fork, and a check there or in kit is red without the repair
- [ ] launcher.right-at-another-scale is green with the dock, 5 runs of 5

## Log

- 2026-12-28T14:17Z started
