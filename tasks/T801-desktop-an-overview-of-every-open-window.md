---
id: T801
title: Desktop: an overview of every open window, grouped by app, where things keep their place
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-23
updated: 2026-12-30T23:52Z
blocked: The owner's word on the study's layout: its entries are in the canvas (Prototypes, Overview).
---

## Goal

For later, not now. The owner, 2026-12-23, to the coordinator: "For future DE work: we'll need some sort of mission control equivalent. But with maybe a better way to group apps and more stability to the location of things."

What it is, as the coordinator reads it: one gesture or key shows every open window at once, and a press on one goes to it.

The two things the owner asks to do better than macOS:

- Grouping: an app's windows are seen as belonging together.
- Stability: a window is found where it was the last time. macOS lays the windows out anew each time from their sizes and positions, so the same window moves about; here opening one more window should not move the others.

What it builds on: virtual desktops and the touchpad's gestures (T629), the motion standard (D229), the app's name and icon from its id (T773), and the dock, which shows the same apps (T780). It also bears on the open question of what the way back to the desktop shows (Q99).

## Done when

- [x] A short study of how other systems lay out such a view and what people say of it, from public sources
- [x] Two or three layouts in the canvas over invented windows (few, many, several of one app, several desktops), where windows open and close, so that the owner can judge the grouping and that things stay in place
- [ ] The owner has chosen; then the design for the compositor: live pictures of the windows, the gesture that follows the fingers, the keys, and that no app can hold it up

## Log

- 2026-12-28T02:39Z assigned: kit-coordinator
- 2026-12-28T23:19Z assigned: t2315-between-people
- 2026-12-28T23:20Z started
- 2026-12-28T23:20Z Items 1 and 2 only, for the 69th: the study, and layouts in the canvas over invented windows. No compositor work, and no question is sent: the entries are left for the owner. On kit/t801-overview, from kit/joint-68 at 091fa2d28a.
- 2026-12-29T00:02Z checked: A short study of how other systems lay out such a view and what people say of it, from public sources
- 2026-12-29T00:02Z checked: Two or three layouts in the canvas over invented windows (few, many, several of one app, several desktops), where windows open and close, so that the owner can judge the grouping and that things stay in place
- 2026-12-29T00:07Z The study and the layouts are in the 68th's joint tree. The owner looks at "Overview: choose" in the canvas whenever they like; the study recommends the first layout.
- 2026-12-29T01:19Z kit/joint-68 is red on arm64 (run 52421226673, first-frame.entries): the 19 held entries of the study play their entrance as they are shown, against D70. The sheet, a window that a preview begins with, and also each title under a picture.
  - Repaired on kit/t801-first-frame: only what the person brings in after the entry was there enters, and useOverview says what that is. The same check runs on the state before and after it in gh-52424218414.
- 2026-12-29T01:26Z first_frame.py "Overview" is green with the repair, 19 of 19 (gh-52424218414). The state before it was not run there: the job's checkout has no history, so my script compared the repair with itself.
  - The second kind of red in the same run (the snapshot checks, labels off the center line) had one cause: the menu title, the windows' titles and the desktops' names had no group of their own. They have one now. No label was off its own button.
  - gh-52425141136 runs both before and after, with the snapshot runner's checks over all prototypes.
- 2026-12-29T01:42Z Repaired and proven, for the 68th: kit/t801-first-frame, base 77f357b716, head f9f34b9819 (gh-52425141136).
  - first_frame.py "Overview": on the files of the joint branch 0 of 19 pass, with the repair 19 of 19.
  - The snapshot runner's checks over all 167 entries of the prototypes at scale 2 (alignment, window layout, blur in light and dark, buttons on a material): no red line, and nothing excepted for the overview. The half point at the shrunken windows' close buttons is there at scale 1 only, where the prototypes are not judged.
  - The 50 settled pictures are the same as before, byte for byte. What comes in by a press in "Overview: choose" and in a held entry is the same in number as before.
- 2026-12-29T01:43Z The repair of the study's first frame and of its labels' groups is read by the coordinator and joined into the desktop's 68th build (branch head f9f34b9819). Before it 0 of 19 held entries were whole at once, with it 19 of 19 (gh-52425141136).
- 2026-12-29T03:24Z blocked: The owner's word on the study's layout: its entries are in the canvas (Prototypes, Overview).
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-30T23:49Z Branding compared Places and Columns for the naming choice. Both give each app a familiar spot, though windows can shift within a group.
  - A name should work with either layout and leave the actual desktop arrangement out of it.
- 2026-12-30T23:49Z The owner, 2026-12-30: "We're going to need a task to start working on the 'mission-control'-like interaction (need to find a better name)." The prototype of the study is being made ready for Open Preview; then the layout and the name are asked here.
- 2026-12-30T23:49Z Branding sent five names to the Kit coordinator for the layout question. The recommendation is Window Map, as in “Swipe up to show the Window Map.”
  - Panorama emphasizes seeing the whole scene. Light Table suggests comparing windows side by side.
  - Constellation suggests familiar groups. Overview keeps the name in the prototype.
  - The name remains open and can be chosen independently of the layout.
- 2026-12-30T23:49Z Names proposed for the choice, asked together with the layout: Window Map, Panorama, Light Table, Constellation, Overview (the plain one of the prototype).
- 2026-12-30T23:52Z Preview for the owner being made ready on kit/t801-preview (a4b6286080): whole at 100%, opens with the overview shown, fewer and plain switches, an entry with A and B side by side. Trying it with real input on a hosted runner next.
