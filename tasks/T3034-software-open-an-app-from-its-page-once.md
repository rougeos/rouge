---
id: T3034
title: Software: open an app from its page once it is installed
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:27Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t3034-open: Apps/Software/Open after install; Apps/Software/Open with an update ready; Apps/Software/Open that fails; Apps/Software/Installed app with no window; Apps/Software/Library with Open; Apps/Software/Check for updates: one found; Apps/Software/Check for updates: up to date; Apps/Software/Check for updates: no network
---

## Goal

Seen on image 39: after an install, Software offers no way to open the app, neither on its page nor in Library. The person has to find it in the launcher.

Where Install stood, the page should offer Open. So should the app’s row in Library, if that fits.

A design for the owner, over sample data, together with T2982 (checking for updates now), as both are on the same screens.

## Choice

May Open and Check for Updates look and work like this in Software? In Open Preview, press Install in “Open after install”, then look at “Library with Open” and “Check for updates: one found”.

1. Yes, as shown
2. Yes, but without Open in Library
3. Something should change (say what)

Lean: 1

## Thread

- 2027-01-01T11:03Z agent, iteration 1: Open and Check for Updates in Software, over sample data.
  - In Open after install, press Install: Open comes in its place. Remove… is on a line of its own below.
  - With an update ready, Update comes first and Open stands beside it.
  - Library has a small Open on each app. An app with no window, such as a command for Terminal, has none.
  - Updates has Check for Updates, with the time of the last check. It is in the Software menu too. Automatic updates stay as they are.

## Done when

- [ ] The owner has seen Open on the page and in Library
- [ ] Open starts the app or brings its window to the front, and says so if it can’t
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:48Z started: A design for the owner begins on kit/t3034-open, on top of desktop 90 and Software's folder access (T2891).
- 2027-01-01T10:51Z t3034-design: read how Software may start an app. It runs in a sandbox and today cannot: startApp refuses there, and the apps service has no call to start one or to say whether an app has a window. Designing over sample data; OS would add both.
- 2027-01-01T10:53Z t3034-design: a first design is on kit/t3034-open at a3e6b2d7d, eight canvas entries over sample data. Open stands where Install stood, Removal under it. Types and 299 Software tests pass on the Mac, and kit's component tests. The native module for the preview is building (run 53128337703); stills follow.
- 2027-01-01T11:02Z t3034-design: the design is ready for the coordinator to look at, on kit/t3034-open at f92ef1dfb, with eight canvas entries.
  - Types pass, Software's 299 tests pass and kit's component tests pass, on the Mac.
  - Stills of every entry, light and dark, were drawn off screen and looked at. The branch's Mac module is fetched.
  - Not checked: presses and movement in a running window, the menu bar, an installed image.
  - Before Open can work, OS has to add a call that starts an app and a fact saying whether it has a window.
- 2027-01-01T11:03Z preview: canvas kit/t3034-open: Apps/Software/Open after install; Apps/Software/Open with an update ready; Apps/Software/Open that fails; Apps/Software/Installed app with no window; Apps/Software/Library with Open; Apps/Software/Check for updates: one found; Apps/Software/Check for updates: up to date; Apps/Software/Check for updates: no network
- 2027-01-01T11:03Z asked: May Open and Check for Updates look and work like this in Software? In Open Preview, press Install in “Open after install”, then look at “Library with Open” and “Check for updates: one found”. (1: Yes, as shown; 2: Yes, but without Open in Library; 3: Something should change (say what))
- 2027-01-01T12:27Z The design is also built on desktop 91 and together with the page that stays still (T3039): kit/t3034-t3039-join, 666000423b. All 342 tests of Software pass on both processors. It can go into desktop 92 after the owner's answer; the preview here is unchanged.
