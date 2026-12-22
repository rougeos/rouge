---
id: T225
title: Notifications and controls on black beside a cropped desktop
status: done
owner: overlays agent
area: kit
created: 2026-12-19
updated: 2026-12-21T23:29Z
parent: T203
---

## Goal

The owner, 2026-12-18, after seeing the notification candidates (T203): "For the notification center, let's try something else.

If we look at the desktop option where the space UNDER the menu bar is rounded, with the menu bar itself black, we can try something in the same direction: The control center + notification center would be to the right, and would open by having the rounded area be cropped to the left.

It wouldn't move the windows, it would crop instead. And the notification center/control center would be on the back space to the right."

The coordinator's reading: on the rounded-desktop variant with the black menu bar (T133), the desktop is a rounded area under the bar.

Opening the panel makes that area narrower from the right (its right edge, with its rounded corners, moves left);

everything inside stays where it is and is clipped;

the black that appears at the right, continuous with the black bar, holds the quick controls (T193's) and the notifications (T203's).

"back space" is read as "black space".

## Choice

The direction you described is in the canvas: Prototypes / Desktop, 'Desktop: notifications and controls on black (compare)', live.
On the black-bar desktop the clock (or the key's stand-in) opens the column: the rounded area gets narrower from its right edge, nothing inside moves (Messages is placed so that you see it cut, not pushed), and the quick controls and the notifications sit on the black at the right.
Escape or a press on the wallpaper closes it; a press on a window's visible part goes to the window.
Switches: motion (a 0.22 s slide of the edge, or none), width (320, 360, 400), controls or notifications first, the cut edge's corners, the dock staying or re-centering, and banners inside the area or in a small black bay.
Seven more entries show the cases.
One thing to look at: the controls and the notices are in cards that follow the appearance, so in light mode they are white cards on the black; the alternative is content that is always dark on the black, as the bar is.

1. As built: slide, 360 pt, controls first, cards that follow the appearance
2. As built, but always dark on the black (no white cards in light mode)
3. As built, without the motion
4. Prefer the earlier side panel over the desktop (T203)

## Answer

- 2026-12-21T04:00Z wrote: I gave feedback in a different task, you can move that feedback here. Escape and click anywhere on desktop closes: yes (doesn't give the click to an app). Better controls: feedback given in other task.

## Done when

- [x] A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar and the rounded area under it: the control center and the notification center sit on black to the right, shown by cropping the rounded area from its right edge;
  - windows, wallpaper and dock do not move, they are cropped
- [x] Opened and closed from the bar's end and by a key; the keyboard, the roles and the names held by a behaviour check;
  - case entries (closed, open with few and many notices, light and dark, a window under the crop)
- [x] The choices that are the owner's named with options (motion or none, the panel's width, what a banner does in this design, the dock); the candidates already shown unchanged
- [x] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T00:16Z started
- 2026-12-19T00:22Z Built the crop (an additive prop of the desktop), the column on black (a design of the center), the live entry and seven case entries, a test app and a behaviour check;
  - first quick checks on the remote machine next.
- 2026-12-19T00:31Z The earlier entries' pictures (116, light and dark, every Desktop entry) are identical before and after, compared pixel by pixel on the remote machine.
  - The behaviour check passed its keyboard, roles, clearing and not-moved parts; the press tests measured the wrong edge and are fixed.
  - The remote machine is busy, so the workflow is started on the branch.
- 2026-12-19T00:32Z Workflow run started on kit/t225 (run 50418777838); a section 11 for this direction is in kit/design/notifications.md.
- 2026-12-19T00:35Z Remote quick run: the behaviour check passes all ten parts (opens focused, roles and names, clock expanded, Escape back to the clock, clear one, not moved, no press under the black, a press where the window shows, clear all, a press on the background closes).
  - Pictures of the eight entries read in light and dark. The narrow entry now shows Files alone (the picture checks stopped on Messages reaching past a 1280 screen).
- 2026-12-19T00:35Z checked: A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar and the rounded area under it: the control center and the notification center sit on black to the right, shown by cropping the rounded area from its right edge;
  - windows, wallpaper and dock do not move, they are cropped
- 2026-12-19T00:50Z Run on the previous commit: the picture checks measured Messages' close button covered by Files (the checks cannot see a window over another);
  - Messages now in front, as on the other desktop entries, and still the window cut by the crop. New run started by the push.
- 2026-12-19T01:14Z Run 50421023161 on e30c7fd7 passed (build, unit-pictures, conformance, behaviour 1 and 2). Its pictures of the on-black entries were read, light and dark.
  - Done on the branch kit/t225; picks and the question for the owner are in section 11 of kit/design/notifications.md. Ready for the coordinator.
- 2026-12-19T01:14Z checked: Opened and closed from the bar's end and by a key; the keyboard, the roles and the names held by a behaviour check;
  - case entries (closed, open with few and many notices, light and dark, a window under the crop)
- 2026-12-19T01:14Z checked: The choices that are the owner's named with options (motion or none, the panel's width, what a banner does in this design, the dock); the candidates already shown unchanged
- 2026-12-19T01:16Z Landed on main as 46a2dab8 (branch run 50421023161 read: 7 arm64 jobs green; clean merge; merged tree type-checked, structure and style tests 10/10).
  - The owner's canvas took the eight entries with no restart (healthy, 223 entries). Every entry rendered on the Mac before and after: 427 of 430 pictures identical;
  - the motion loops differ as always, and one overlay picture ('every change in C', light) differed once and matched the earlier picture in three further renders, so it is that entry's own unsteadiness, not this change (to look at separately).
  - The coordinator looked at 'open with a few' (light) and 'open with many' (dark): the rounded area is cut from its right, Messages is clipped where it was, the controls and the notices sit in two cards on the black.
  - Note for the owner's question: in the light appearance the cards are white on the black.
- 2026-12-19T01:16Z checked: Looked at by the coordinator on main and put to the owner
- 2026-12-19T01:16Z asked: The direction you described is in the canvas: Prototypes / Desktop, 'Desktop: notifications and controls on black (compare)', live.
  - On the black-bar desktop the clock (or the key's stand-in) opens the column: the rounded area gets narrower from its right edge, nothing inside moves (Messages is placed so that you see it cut, not pushed), and the quick controls and the notifications sit on the black at the right.
  - Escape or a press on the wallpaper closes it; a press on a window's visible part goes to the window.
  - Switches: motion (a 0.22 s slide of the edge, or none), width (320, 360, 400), controls or notifications first, the cut edge's corners, the dock staying or re-centering, and banners inside the area or in a small black bay.
  - Seven more entries show the cases. One thing to look at: the controls and the notices are in cards that follow the appearance, so in light mode they are white cards on the black;
  - the alternative is content that is always dark on the black, as the bar is.
  - (1: As built: slide, 360 pt, controls first, cards that follow the appearance; 2: As built, but always dark on the black (no white cards in light mode); 3: As built, without the motion; 4: Prefer the earlier side panel over the desktop (T203))
- 2026-12-21T02:07Z reworded: The direction you described is in the canvas: Prototypes / Desktop, 'Desktop: notifications and controls on black (compare)', live.
  - On the black-bar desktop the clock (or the key's stand-in) opens the column: the rounded area gets narrower from its right edge, nothing inside moves (Messages is placed so that you see it cut, not pushed), and the quick controls and the notifications sit on the black at the right.
  - Escape or a press on the wallpaper closes it; a press on a window's visible part goes to the window.
  - Switches: motion (a 0.22 s slide of the edge, or none), width (320, 360, 400), controls or notifications first, the cut edge's corners, the dock staying or re-centering, and banners inside the area or in a small black bay.
  - Seven more entries show the cases. One thing to look at: the controls and the notices are in cards that follow the appearance, so in light mode they are white cards on the black;
  - the alternative is content that is always dark on the black, as the bar is.
  - (1: As built: slide, 360 pt, controls first, cards that follow the appearance; 2: As built, but always dark on the black (no white cards in light mode); 3: As built, without the motion; 4: Prefer the earlier side panel over the desktop (T203))
- 2026-12-21T04:00Z Answered through T203 (owner, 2026-12-21): the on-black column is the direction; the zone is actually black with no boxes around controls and notices;
  - better quick controls, with Android's as inspiration; a softer end to the opening and closing movement;
  - what is under revealed with a zoom and a fade. Next round with T203's agent.
- 2026-12-21T04:00Z answered: I gave feedback in a different task, you can move that feedback here. Escape and click anywhere on desktop closes: yes (doesn't give the click to an app).
  - Better controls: feedback given in other task.
- 2026-12-21T04:02Z Owner, 2026-12-21: 'I gave feedback in a different task, you can move that feedback here. Escape and click anywhere on desktop closes: yes (doesn't give the click to an app).
  - Better controls: feedback given in other task.' So a press anywhere on the desktop area closes the column and is not passed to the window under it; sent to the agent with T203's feedback.
- 2026-12-21T04:02Z Owner's answer folded in (2026-12-21): Escape and a press anywhere on the desktop close the column, and that press is not passed to the window under it; the column on real black without cards;
  - a softer end to the edge's motion and a zoom and fade reveal of the column's content.
- 2026-12-21T04:11Z Stage (a) at c64ff6e8: the column on the bar's black with no boxes, content in the dark treatment, notices separated by space and type (two looks: under the app's name, proposed; each with its tile);
  - a press anywhere on the cropped desktop closes the column and reaches nothing under it;
  - the edge on a 0.45 s critically damped spring (provisional, one constant CROP_MOTION), the content revealed from 96% with a fade 60 ms behind;
  - sliders for duration, zoom and delay. Checks added for the black, the dark treatment, the press and the easing frame by frame.
- 2026-12-21T05:01Z Column on black:
  - really black in both appearances (checked on pixels), no boxes, dark treatment;
  - Escape or a press anywhere on the desktop closes it and the press reaches nothing (checked: onblack.press-on-window-closes);
  - motion softer with a zoom and fade reveal (checked frame by frame).
  - Pushed at 29e34d59 on kit/t203-notifications.
- 2026-12-21T06:30Z Branch kit/t203-notifications at f9254aa8 passed its workflow run (50740186541): the column on black, its motion and reveal, and the Control Center in it.
- 2026-12-21T07:35Z On main with T203 as 933c831f (D207). The owner's remaining choices are asked on T203 (the way in) and T193 (the Control Center's layout).
- 2026-12-21T23:29Z done

## Result

On main with T203 as 933c831f (D207). The owner's remaining choices are asked on T203 and T193.
