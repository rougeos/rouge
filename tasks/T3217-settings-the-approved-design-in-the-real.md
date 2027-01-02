---
id: T3217
title: Settings: the approved design, in the real app
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:42Z
parent: T118
---

## Goal

Settings becomes the app the owner approved.

The owner on T372, 2027-01-02: "Everything else is good for this iteration. We'll tweak once it's live. Finally! Ship it, great job."

An area or a row shows only once it works. Nothing is drawn that does nothing.

The order:

- 1. The frame: the sidebar with its areas, tabs, and today's pages in their new places.
- 2. Battery and Sleep, Keyboard, Sound, Network and Devices, redrawn as designed with what they do today.
- 3. Apps: the list with a page for each app, after the owner's word on T2891 and T3109, with default apps and updates.
- 4. Screen with sizes (T3209), Appearance with the Dock (T3184), Storage (T802).
- 5. Notifications, Maintenance, Language & Time, Privacy, each as its system is there.
- 6. Search (T3206), when the owner has chosen.

## Done when

- [ ] Every setting that works today has its place in the approved areas, and none is lost
- [ ] Each area of the design that has a system behind it is built and seen on an installed image
- [ ] What the design shows and no system does yet is listed, each with the task it waits for

## Log

- 2027-01-02T09:19Z The order changed after Kit's list of what each page has behind it today.
  - 1. The frame (T3218), with today's pages.
  - 2. Appearance: light and dark, the accent, the wallpaper, and the Dock after the owner's word on T3184. Language & Time: language, formats, time zone. Both work already and have no page.
  - 3. Battery, Keyboard & Mouse, Sound, Network and Devices, redrawn.
  - 4. Apps, after the owner's word on T2891 and T3109.
  - 5. Screen with sizes (T3209), Storage (T802), Maintenance, Notifications, Privacy, Accessibility, each as its system is there.
  - 6. Search (T3206).
  - No system yet, so not shown: printers, VPN, shared folders, other users, internet accounts, backup, starting over, agents. The touchpad's switches wait for T3198.
  - Settings that the design gives no place: Developer Mode and Environments stay in Account, Open Apps Again goes to Apps, Mute to Sound's Output, the microphone's and identity check's answers to Privacy.
- 2027-01-02T09:26Z OS answered what Settings can do on image 48, read in the code and not tried:
  - Works now, page missing: other users (an administrator: list, add, kind, reset, remove), one's own name, the delay before the password, language and formats (from the next sign-in), restart, a new recovery key. My entry before said that other users have no system: wrong.
  - Works once Kit offers it to apps: the battery's history (7 days, so no 10 days), what the last sleep used, the limit at 80% where the computer has one.
  - After work of OS: version and updates (T3221), encryption and integrity (T3222), starting over (T3223), setting the time zone (T2960, waits for the owner).
  - Not possible, left out: battery use per app, a zone by itself.
  - The order after Appearance and Language & Time: Other Users (T3224), then Battery.
- 2027-01-02T09:26Z Battery, settled with OS: the history shows 24 hours and 7 days, as long as the system keeps it. Instead of battery use per app, each app's share of processor time can be shown, under that name and never as energy (T379).
- 2027-01-02T09:29Z Kit makes the battery's history, the last sleeps and the charge limit available to apps (T3225). The chart stays in Settings until a second app wants one.
- 2027-01-02T10:16Z Joined on kit/apps-settings at 731ebe5feb: the frame (T3218), Appearance (T3219), Language & Time (T3220), Kit's links to Account and Environments (T3203) and kit/t372-merge at d37eaf8273.
  - Types and 211 tests pass. One test looked for a page too early and failed on a fast machine, on the frame's branch too; it waits for the page now.
  - Every page drawn and the new ones looked at. Window checks run for both processors: gh-53283353900 (arm64), gh-53283368705 (x86_64).
  - Kit takes it into desktop 100 if it is ready before 99 lands, else into 101.
- 2027-01-02T10:38Z Given to Kit for the next desktop: kit/apps-settings at 3686b6b53d. 206 window checks pass on both processors (gh-53284489388 arm64, gh-53284511608 x86_64) at the commit before the README's.
  - Left: seen on an installed image, by mouse, keyboard and screen reader.
- 2027-01-02T10:42Z In desktop 100: Kit's join at 843c973380 holds it, and its checks run on both processors. It lands on main when they are green.
