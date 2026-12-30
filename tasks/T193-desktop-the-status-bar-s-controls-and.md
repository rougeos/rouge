---
id: T193
title: Desktop: the status bar's controls and the panels they open
status: in-progress
owner: status items agent
area: kit
created: 2026-12-18
updated: 2026-12-29T23:51Z
blocked: Its panels are tasks of their own now: Wi-Fi, sound, battery and Bluetooth, each with its own look to be judged. This one closes with the last of them.
---

## Goal

The owner, 2026-12-18: "To add to what we'll need: - UI for all the status bar controls. - UI for overlays (audio change, brightness change, etc)."

This task is the first item: what each status item at the menu bar's end opens.

To design and build once the menu bar itself (D80, T079) is real:

the list of status items (network, sound, battery and power, Bluetooth, the clock and calendar, displays and brightness, the keyboard's input source, focus or do not disturb, the camera and microphone indicators of T110, the running-in-the-background indicators of T108, the account's menu),

and for each its icon states and the panel it opens.

The shell runs no app code and takes what apps contribute as data (spec 15).

## Choice

The Control Center is on main, after Android's quick settings as you asked: a tile toggles in one press and is filled with the accent when on; a chevron on a tile opens its detail in place; brightness and volume are bars the column's width.

In your canvas: Prototypes / Desktop / "Desktop: Control Center (compare)" shows three layouts side by side.

Which layout?

1. A: two columns of wide tiles, every tile with its name and state line (the agent's pick; the tallest)
2. B: wide tiles for the four with a state worth reading, round toggles named under the circle for the rest
3. C: wide tiles and icon-only squares (the densest; squares are learned by their icon)

Lean: 1

## Answer

- 2026-12-21T08:53Z option 1: A: two columns of wide tiles, every tile with its name and state line (the agent's pick; the tallest); The default thing you have is good. Let's try changing the transition to 0.3s, and also, let's try using a blur-fade on the content instead of just fade. I believe we have standardized that effect.

## Done when

- [x] An inventory of the status items with, for each, what macOS shows and what we show, put to the owner to choose from, as the controls inventory was
- [ ] The panels the owner chose, built from kit's components on the menu material, shown in a canvas prototype of the menu bar with made-up state; keyboard reachable
- [x] What each panel needs from the base system (the services it reads and commands) listed for the OS coordinator

## Log

- 2026-12-18T11:11Z assigned: kit coordinator
- 2026-12-18T12:13Z assigned: status items agent
- 2026-12-18T12:13Z started
- 2026-12-18T12:14Z Given to an agent, first item only: the inventory of status items in kit/design/status-items.md, a recommendation, and a proposed question for the owner's inbox. Branch kit/t193.
- 2026-12-18T12:14Z Read the brief's sources: vision, D80, D84 to D88, D173, spec 15 and 32, the desktop prototype's status row, the component inventory.
  - Found: the image today has systemd-networkd and wpa_supplicant, upower, iio-sensor-proxy, fwupd, PipeWire; NetworkManager, BlueZ and geoclue exist in freedesktop-sdk but are not in the image;
  - no power-profiles daemon and no input-method daemon in either.
- 2026-12-18T12:17Z Read how macOS (the current interface guidelines on menu bar extras: a menu, not a popover, unless too complex; the privacy indicators), Windows 11 and GNOME present these.
  - Checked kit's exports and icon names. Writing kit/design/status-items.md on branch kit/t193.
- 2026-12-18T12:20Z Inventory written: kit/design/status-items.md (row in kit/design/README.md), commit 029c3dcf on kit/t193, pushed (docs only, no workflow run).
  - 20 candidates, each with macOS (classic and current), Windows 11 and GNOME where they differ, our icon states and menu rows named with kit's components, and the base system's part.
  - Missing kit pieces M1 to M11 (status item, a control in a menu row, a rich menu row, a month grid, notifications, a level bar, a panel on the menu material, tiles).
  - For the OS coordinator: the image runs systemd-networkd, not the NetworkManager spec 04 assumes; BlueZ and geoclue are in freedesktop-sdk but not the image;
  - no power-mode service and no input-method daemon in either.
- 2026-12-18T12:20Z Recommendation: one menu per item as the classic guidelines say (a menu, not a popover), no gathered panel for now;
  - by default network, sound, battery, Bluetooth, the clock, the input source with two or more;
  - indicators (capture, background apps, agents) only while active and never removable, at the start side so fixed items never move; calendar, notifications and Do Not Disturb under the clock;
  - lock, sleep, restart, shut down in a system menu at the bar's start like the Apple menu.
- 2026-12-18T12:20Z Proposed question for the coordinator to ask (not asked): The menu bar's status items: how should they work? (kit/design/status-items.md, section 6).
  - Options: 1 Classic Mac, each item its own menu, power commands in a system menu at the bar's start (recommended);
  - 2 Classic plus a Control Center of tiles for Bluetooth, brightness, night light, Do Not Disturb, accessibility; 3 One gathered panel as Windows 11 and GNOME;
  - 4 Build 1 and 2 in the canvas first and choose by looking.
- 2026-12-18T12:20Z checked: An inventory of the status items with, for each, what macOS shows and what we show, put to the owner to choose from, as the controls inventory was
- 2026-12-18T12:20Z Correction: the first item was checked too early. The inventory is written, but it has not yet been put to the owner: that happens when the coordinator asks the question.
  - The tool has no uncheck command, so this note stands in for one.
- 2026-12-18T12:21Z asked: The menu bar's status items: how should they work? The inventory is kit/design/status-items.md (20 candidates, each with what macOS, Windows and GNOME show and what we would show).
  - In every option the camera, microphone, screen and location indicator, the background-apps indicator and the clock are always there, and nothing changes on hover.
  - (1: Classic Mac (recommended): each item opens its own menu. By default network, sound, battery, Bluetooth and the clock, plus the input source when you have two. The clock opens the calendar, notifications and Do Not Disturb. Brightness, accessibility and the like are items you add in Settings. Lock, sleep, restart and shut down go in a system menu at the bar's start, like the Apple menu.;
  - 2: Classic plus a Control Center: the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.;
  - 3: One gathered panel, as Windows 11 and GNOME: network, sound and battery are one button that opens a panel of toggles and sliders, with the power commands in it. The clock opens the calendar and notifications.;
  - 4: Build the first two in the canvas with made-up state, and choose by looking.)
- 2026-12-18T12:59Z The base system's part of the status items is the OS coordinator's T197.
- 2026-12-18T21:02Z From the OS coordinator, for whoever builds the shell's in-use messages and indicators (spec 32 section 1, the 'who holds this?' service, still on its branch): a holder's 'how' gains the value 'unexamined', a program the service could not examine and that may hold the thing.
  - The shell words it as 'could not check X', never as a certain holder; a call that could not look at all fails and never answers 'nothing'. Also on T197.
- 2026-12-18T22:43Z From the OS coordinator, replacing the earlier note here: the 'who holds this?' service is parked and in no image (the owner meant D88 as a principle for dialogs, not a service);
  - it will come back as a library a system app runs with the user's own rights, probably in the desktop layer. The 'unexamined' value is to be forgotten.
- 2026-12-21T02:07Z reworded: The menu bar's status items: how should they work? The inventory is kit/design/status-items.md (20 candidates, each with what macOS, Windows and GNOME show and what we would show).
  - In every option the camera, microphone, screen and location indicator, the background-apps indicator and the clock are always there, and nothing changes on hover.
  - (1: Classic Mac (recommended): each item opens its own menu. By default network, sound, battery, Bluetooth and the clock, plus the input source when you have two. The clock opens the calendar, notifications and Do Not Disturb. Brightness, accessibility and the like are items you add in Settings. Lock, sleep, restart and shut down go in a system menu at the bar's start, like the Apple menu.;
  - 2: Classic plus a Control Center: the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.;
  - 3: One gathered panel, as Windows 11 and GNOME: network, sound and battery are one button that opens a panel of toggles and sliders, with the power commands in it. The clock opens the calendar and notifications.;
  - 4: Build the first two in the canvas with made-up state, and choose by looking.)
- 2026-12-21T04:17Z answered:
  - option 2 (Classic plus a Control Center: the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.);
  - Some icons that need quick access are directly in the menu bar, but they'll also get larger controls in the control center (another task tracks the control center I believe).
- 2026-12-21T04:21Z Owner, 2026-12-21: option 2, classic plus a Control Center, adding: 'Some icons that need quick access are directly in the menu bar, but they'll also get larger controls in the control center (another task tracks the control center I believe).'
  - The coordinator's reading: each default item keeps its own menu in the bar (network, sound, battery, Bluetooth, the clock, the input source when there are two); one more icon opens a Control Center of tiles (Bluetooth, brightness, night light, Do Not Disturb, accessibility), and the bar's own items (network, sound, battery) also have larger controls there.
  - The Control Center is the quick controls of the column on black (T203, T225), which the notifications agent is designing now; told to it. Decision record to be drafted with that work.
- 2026-12-21T07:35Z asked: The Control Center is on main, after Android's quick settings as you asked: a tile toggles in one press and is filled with the accent when on; a chevron on a tile opens its detail in place; brightness and volume are bars the column's width. In your canvas: Prototypes / Desktop / "Desktop: Control Center (compare)" shows three layouts side by side. Which layout? (1: A: two columns of wide tiles, every tile with its name and state line (the agent's pick; the tallest); 2: B: wide tiles for the four with a state worth reading, round toggles named under the circle for the rest; 3: C: wide tiles and icon-only squares (the densest; squares are learned by their icon))
- 2026-12-21T08:53Z answered: option 1 (A: two columns of wide tiles, every tile with its name and state line (the agent's pick; the tallest)); The default thing you have is good. Let's try changing the transition to 0.3s, and also, let's try using a blur-fade on the content instead of just fade. I believe we have standardized that effect.
- 2026-12-21T09:01Z Owner, 2026-12-21T08:53Z: layout A ('two columns of wide tiles, every tile with its name and state line'). 'The default thing you have is good. Let's try changing the transition to 0.3s, and also, let's try using a blur-fade on the content instead of just fade. I believe we have standardized that effect.' Given to the notifications agent as part of the design round on T203 (the same column); D210 gets layout A written in when the round is settled.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. The status bar's prototype exists; the next step waits for the owner's design answers on the bar's pills (T347) and for the shell pieces on the image
- 2026-12-27T21:44Z checked: What each panel needs from the base system (the services it reads and commands) listed for the OS coordinator
- 2026-12-27T21:44Z What each panel needs from the base is listed in kit/design/status-items.md, section 7. Not built yet: the bar's own menus for Bluetooth, sound and battery (D210).
- 2026-12-27T22:01Z Three of the bar's menus had no task: sound (T2222), battery (T2223), Bluetooth (T2224). They follow the Wi-Fi menu (T1897), whose look the owner is judging: one round's answer serves all four.
- 2026-12-29T23:51Z blocked: Its panels are tasks of their own now: Wi-Fi, sound, battery and Bluetooth, each with its own look to be judged. This one closes with the last of them.
