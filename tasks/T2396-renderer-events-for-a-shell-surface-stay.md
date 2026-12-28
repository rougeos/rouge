---
id: T2396
title: launcher.right-at-another-scale is red with the dock: the check takes the frame before the panel
status: done
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
---

## Goal

The line `launcher.right-at-another-scale` is red in most runs since the dock is there, and hides other faults of a run. The launcher itself is right.

The cause, measured in 12 sessions of the real check (gh-52327082989), red in each:

- Headless, the control socket's `picture` is the frame drawn last. If a frame is under way when the key comes, that is the frame before the panel. The panel follows one refresh later, as it should.
- Of 36 openings, the 26 with an empty picture had the panel on the screen 23.7 ms or more after the key. Each panel that was there within 19 ms was whole in its picture.
- With the dock a frame is under way more often: the check starts apps that end without a window, and the dot of an app that opens moves. (Read from the code; gh-52329651953 measures it.)

The repair: the picture's answer says how many frames had the open panel, and the check takes the first of them.

What this task said before, and is wrong:

- That the program loses a wake-up. It is inside one turn in that time, and reads the rest when the turn ends.

What stays open, and is not this line's cause:

- Now and then one frame of the launcher takes 350 to 460 ms on the software driver. The plain renderer had it in 2 of 3 sessions once (gh-52310211591) and in none of 18 later. The cause is not known.

## Done when

- [x] The cause is named, with a measurement that shows it
- [x] The compositor says which of the panel's frames a picture is, with a check of its own that is red without it
- [x] The check takes the first frame that has the panel, and is red with the old fault of T1185 put back
- [x] launcher.right-at-another-scale is green with the dock, 6 runs of 6

## Log

- 2026-12-28T14:17Z started
- 2026-12-28T14:50Z Tracing the renderer in a hosted job, at its pin (pin-2026-12-28c). No cause yet.
  - Two traces ran: one that writes each line at once (gh-52314661461, three sessions) and one that keeps them in memory (gh-52316839057, eight sessions). Neither had a late frame callback, so even that much tracing hides it.
  - What they do show: the look for unread events before the loop sleeps is sound in every turn seen, and the branch I suspected in poll_once was never taken.
  - Without a trace the check launcher.right-at-another-scale was red again today, on kit/t780-menu (gh-52315512561). It passed in T741's run 52305962367 on x86_64, before the dock.
  - Under way: gh-52319289467, the plain renderer first and then one with marks that are numbers alone.
  - What it may reach beside the launcher, from t2200-system-menu: a launch token waits on a queue of its own in the renderer, 2 s at most. Not seen.
- 2026-12-28T15:09Z It is not a lost wake-up. What this task says of one is wrong; the mistake is mine.
  - A trace of marks that cost almost nothing (gh-52319289467) caught late frame callbacks in 8 of 12 sessions, all of one kind.
  - The loop does not sleep in that time. It is inside one turn, between asking for the launcher's frame and handing over its picture. What came meanwhile is read when that turn ends, which looked like a wake-up that never came.
  - So one picture takes about 400 ms where the others take 25. It is the launcher's first picture of all, or its first at another scale.
  - The plain renderer had none in 8 sessions of the same job, and I do not know why.
  - Next: what the thread does in those 400 ms. Under way in gh-52322573831: each thread's time on a processor, a stack, and the same with the driver's compiled shaders kept between sessions.
- 2026-12-28T15:09Z The count in the entry before is wrong: late callbacks were in all 12 marked sessions, not 8. I have read the four others now; they are of the same kind.
- 2026-12-28T15:16Z gh-52322573831 (10 sessions, nothing written but the protocol log): no slow picture in any, with the driver's compiled shaders kept or not. The stack tool was missing on that machine and my sampler stopped at its first use, so it says nothing about the threads.
  - Next: gh-52323985146, the check's own steps with no log at all, twelve sessions, each thread's time on a processor at every opening.
- 2026-12-28T15:33Z Two trials of the real check gave nothing: gh-52325623560 lacked the program for its window, and gh-52327039625 was started with the same fault and ended by me.
  - gh-52327082989 has it: the check as it stands up to its red line, 12 sessions, the driver's compiled shaders fresh, kept and off.
  - From T2411, measured on both processors: that driver compiles a shader again when the picture it reads has a side that is a power of two. So a size nothing used before can cost it once more.
- 2026-12-28T15:45Z Found: the check takes its picture one frame early when a frame is already under way. A person sees nothing wrong. The check will take the first frame that has the panel, by numbers the compositor gives.
- 2026-12-28T15:48Z reworded the title; it was: Renderer: events for a shell surface stay unread until something else wakes the program
- 2026-12-28T15:48Z reworded the goal; it was:
  - On Linux a program of the desktop sometimes leaves what the compositor sent to one of its shell surfaces unread, until something else wakes it. In the logs that was about 450 ms, and it ended only because the check asked the program something.
  - What a person can see of it today: on a screen lower than 680 points the launcher comes a moment late at its key. The panel asks again for its height each time it closes, the answer is left unread, and it draws nothing until it has it.
  - Proven, by a trial with the display's messages written down (gh-52310211591, 1200x800 at scale 1.25):
  - In 2 of 3 sessions one read was late, by 432 and by 456 ms. All other reads of the three logs (166 frame callbacks) were at most 21 ms late.
  - Both late ones came right after a picture was handed over: the program read the display 70 to 90 microseconds after that, and its messages for the connection itself were handled, but those for the surface were not.
  - In one of the two the message left unread was the answer about the size. The next picture of the launcher was then empty.
  - It happens without the dock too. With the dock the check launcher.right-at-another-scale is red 3 of 3, without it green 3 of 3.
  - Not proven:
  - Where the wake-up is lost. By reading, two places could lose it: the loop's last look for messages before it sleeps (window/wayland_wake.rs), and the loop's own read (unix/wayland/event_loop.rs in rune-window).
  - Whether a window of an app can have it too. Popups, blur and the clipboard have queues of their own in the same code.
- 2026-12-28T15:48Z reworded item 1 of 'Done when'; it was: The place where the wake-up is lost is named, with a trace that shows it
- 2026-12-28T15:48Z reworded item 2 of 'Done when'; it was: What else it can reach is told: every kind of surface that has its own queue in the renderer
- 2026-12-28T15:48Z reworded item 3 of 'Done when'; it was: Repaired in our fork, and a check there or in kit is red without the repair
- 2026-12-28T15:48Z reworded item 4 of 'Done when'; it was: launcher.right-at-another-scale is green with the dock, 5 runs of 5
- 2026-12-28T15:48Z checked: The cause is named, with a measurement that shows it
- 2026-12-28T15:48Z The cause is found, and it is the check: it takes the frame before the panel. The goal is written anew.
  - Repaired on kit/t2396-first-picture (34b8d9578, on the 63rd's content 8f2aa4d65); 93332cad6 on it takes out the tooltip's isSilent (T780).
  - Under way: gh-52329627398 (compositor), gh-52329639898 (its faults), gh-52329651953 (the launcher's check six times, T1185's fault, and what draws).
- 2026-12-28T16:08Z checked: The compositor says which of the panel's frames a picture is, with a check of its own that is red without it
- 2026-12-28T16:09Z checked: The check takes the first frame that has the panel, and is red with the old fault of T1185 put back
- 2026-12-28T16:09Z checked: launcher.right-at-another-scale is green with the dock, 6 runs of 6
- 2026-12-28T16:09Z Proven, and with the coordinator for the 64th: kit/t2396-first-picture 93332cad6.
  - 6 runs of 6 green with the dock, every judged picture the panel's frame 1 (gh-52329651953).
  - What drew: the dock says "Broken is opening" for 10 s, 30 frames each half second; the picture right after the key is then one to three frames early. With nothing drawing it is the panel's first, 9 of 9.
  - T1185's old fault put back turns the line red.
  - Compositor 324 passed, 0 failed, 561 unit tests, clippy (gh-52329627398); two faults of the new number seen (gh-52329639898).
- 2026-12-28T16:09Z Kit coordinator: read and in the 64th's tree.
- 2026-12-28T16:33Z Also on x86_64: 3 runs of 3 green with 39 passed each, and T1185's old fault seen (gh-52333492389).
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). The launcher's check at another scale waits for the panel, and was green 6 of 6 with the dock.
