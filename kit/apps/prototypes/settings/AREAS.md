# Settings: the map of areas (T372)

The design of the Settings app, for the first design round. Nothing here is decided: it is what the prototype beside this file shows, and the choices put to the owner.

The owner's words that set the direction (2026-12-22):

> I find the macOS settings utterly confusing. We need to really find a way to crack a simpler organization structure and layout that makes it truly easier for people to find what they're looking for. Also: great, fast search.

So other systems are a reference here, not a model. The organization is chosen by a test (below), and search is the first way in.

The data behind every table is code, so the map, the canvas notes and the prototype cannot drift apart:

- `catalog.ts`: every setting (about 150), grouped into 25 things (Wi-Fi, Display, Backup...).
- `structures.ts`: the candidate organizations, as lists of areas holding things.
- `test-list.ts`: the 58 things people open Settings for, and the scoring.
- `search.ts`: the index and the search.

## 1. The areas

The leading candidate, "Ten rooms": ten areas in plain words, each holding a few things. A room opens on each thing's most used groups; the rest of a thing is one row further in ("All Wi-Fi Settings"). Every setting has one home; other places link to it.

"Where it lives today" names the decision, spec or task that owns the setting in our system. "Not yet" means nothing exists to set.

### Wi-Fi & Bluetooth

- **Wi-Fi**: on or off, networks in range, known networks, asking to join. Today: system-wide network settings (D35, secrets hidden from users); the network stack is still to be settled (T197: systemd-networkd and NetworkManager disagree). Not yet settable.
- **Bluetooth**: on or off, devices, pairing. Not yet.
- **VPN & Shared Folders** (linked): VPN (per user, D35), private networks, shared folders on the network (D169, Q164), Ethernet, proxy. Not yet.
- **Printers** (linked): printers and scanners. CUPS, `~/config/printers`, Q157. Not yet.

### Screen & Look

- **Display**: size in five steps from larger text to more space, with no number to type (D208). How it is drawn is not a setting: apps draw at the exact scale, and drawing larger then shrinking stays behind the compositor's switch for comparisons (the owner on T292, 2026-12-22: "Let's do exact for now" and "No need to expose in settings though."; D208's refinement). Brightness, and adjusting it automatically where there is a light sensor (T601), warmer colors at night (D210), arrangement of several displays, turning the screen off. The X11 per-app 2x switch (D208) is one step in.
- **Appearance**: light, dark or automatic; the accent (D62: configurable); text size; scroll bars; translucency. Apps read these through the settings portal (T340).
- **Wallpaper**: the picture, the lock screen's. D80.
- **Dock & Windows** (linked): the dock's size and place (D151, Q149), window snapping and tiling (D172, Q167), the menus (D202), hot corners. Not yet settable.

### Sound & Notifications

- **Sound**: volume, where sound plays, the microphone and its level, the alert sound. D192, Q178. Not yet.
- **Notifications**: Do Not Disturb, quiet hours, each app's notifications, previews, on the lock screen. D207, D210, D190. Not yet.

### Keyboard & Mouse

- **Trackpad & Mouse**: tap to click, scroll direction, pointer and scroll speed, secondary click, tap and drag, gestures; the mouse its own set. D200, T369, T370, and the touchpad pipeline's list (T271, below).
- **Keyboard**: the shortcut key (Command, Control, or by keyboard: T094, D111), layouts (xkb, T332), shortcuts, autocorrect, dictation, key repeat, Caps Lock (D216, T343; D146, Q145; D147).
- **Keyboard backlight** (T601, being designed; not drawn yet): its level, adjusting it automatically, and when it turns off with the keyboard idle. Shown only where the keyboard has a light, and the automatic switch only where there is a light sensor: the two are reported separately, for the keyboard and for the display. Open, for the owner on T601: whether the settings belong to the person or the computer, and whether a level set by hand holds or only shifts the automatic one.

The touchpad pipeline's draft list (T271, not yet seen by the owner), all applied live by the compositor: natural scrolling (on by default, owner, 2026-12-15); tap to click; tap and drag; drag lock; secondary click by two fingers or a corner; three-finger drag; tracking speed; scroll speed; glide after lifting (on); disable while typing (on); ignore the touchpad when a mouse is connected (off); gestures each on or off (pinch, rotate, smart zoom, swipe between pages, swipe between desktops and show all windows); force-sensing touchpads only: click strength, force click, silent clicking. One set for all touchpads of a user, the mouse its own. The prototype shows the first of these; the rest go into "All Trackpad & Mouse Settings".

### Language & Time

- Language, region, time zone, formats, 24-hour clock, first day of the week, units, setting the time. D154, Q153, D95, D217, spec 04 §5. Not yet.

### Apps, Agents & Privacy

- **Apps**: each installed app (Flatpaks, D21, D24, D26) with its own page: what it can use (camera, microphone, files, notifications), opening at sign-in, running in the background, its size, reset, uninstall. One place to change your mind (D143). Defaults one step in: the common choices (browser, mail, PDF) and a searchable list of every file type, so a default is changed without finding a file first; Files can change a default too (owner, 2026-12-23, answering T572: option 1). Apps must be able to open Settings at a default's own row to invite the person to change it (the owner, the same answer: "We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app."): the invitation's contract is T646 (kit), the Settings side T645 (apps). Not drawn in this round: the list is a row that leads in. D184, D190, D196, D204; the Flatpak permission ceiling is built (T255, T256).
- **Privacy & Security**: the same permissions by kind (camera, microphone, screen recording, location, files, background): one truth, two ways in. The camera and microphone light, which cannot be turned off (D85, D173). Signing in with apps (D173: off by default). The system's integrity (D102, D103, spec 21 §6.9: four states). Reports (D138, Q129).
- **Agents**: what agents can reach (your files, the network, tools), what they ask before doing, and a way into the agent manager. No spec yet: D6, D23, `policy.toml` (spec 05 §2), Q20 to Q22, Q29, Q64.

### You & Accounts

- **You**: name, picture, password, how you sign in (password, fingerprint), asking for the password after sleep (Q65, spec 34 §6), your folder's encryption and recovery key (D22, D28, D120). The accounts service exists (os/accounts, spec 26). Automatic sign-in has no product spec; shown "Not Available".
- **Online Accounts**: accounts that fill Mail, Calendar and Contacts (an Apple, Google or work account), and which of those each fills. D92, spec 17, D149, D150, Q148, Q208, Q209. Passwords and keys (Q180, D196).
- **Other People**: the other accounts on this computer and their kind (administrator, standard, with limits). D111, D112, D128, D131, D158.

### Updates & Backup

- **Updates**: the system's update (an image, applied at the next restart), installing automatically, going back to the previous version (D185: Settings offers it), the channel (Q36; D112: administrators change it), apps' updates (spec 03 §7, D170, Q165, T112, D143). `rouge-update` is built; its timer is not enabled.
  - **Update Apps Automatically** (T852; on by default, D410) is the apps' switch, the App Store included, and separate from the system's own updates. The update service keeps its value, so a press is not yet the answer. Drawn in the entry "Settings: updating apps automatically":
    - The line under the title says the state in the description's place, so the row keeps its height: saving, not saved (the switch goes back), checking what was saved after a lost reply. While it is saved or checked the switch takes no press.
    - A setting that cannot be read is not Off: there is no switch, the line says that automatic updates are paused, and Turn Off and Turn On are offered with neither chosen. With no service there is no switch either, and one button, Check Again.
    - **Update Apps While You’re Away** under it is part of it: off, unreadable or not settled pauses every automatic app update (the apps coordinator, 2026-12-23). Its switch then takes no press and keeps showing its own choice; changing the first never writes the second. The update service has only the first switch so far, so this second one is a proposal. Updating an app by hand is separate from both.
    - A search result turns the switch itself only when its value is known and it can be changed; otherwise it leads to the row.
    - "Saving…" should appear only when a save takes long enough to be noticed: for the real one to settle.
- **Backup**: as simple as Time Machine: one switch and a drive or an online store, the last backup, restore. D100, D116 (restic, to a drive or S3), D126; file history on this disk is not a backup and is said so (D115: a snapshot every 15 minutes, kept 14 days). Spec 20 proposes this page.
- **About This Computer** (linked): name, model, version, serial number, and **Notices**: the licenses and attributions of the software and data the system ships (owner, answering T343, 2026-12-22: "We'll have a page in the settings, or about or something with all the notices."; D221). Where it sits is an open choice (§6); the prototype places it as a row of About This Computer, and search finds it from "licenses", "open source", "legal", "credits", "attribution".

### Battery & Storage

- **Battery & Power**: level and time left; the battery over time; what used it; its health; a charge limit; the power mode, sleep, the lid. D119, D135, D165, D166, spec 22. The owner asked for the history and the health (2026-12-22: "on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware").
  - **Over time**, two ranges. The last 24 hours: the level every half hour, charging periods in a lighter green, low in amber, and the minutes the screen was on each hour under it. The last 10 days: the battery used each day (100% is one full charge) and the hours the screen was on. Pressing an hour or a day selects it in both charts.
  - **What used it**, for the range or the hour chosen: each app with its share and what it did (on screen, in the background, with the camera), then the share no app can be given, said plainly as "The Screen and the System". A footnote says these are estimates.
  - **Health**, where the hardware reports it: a plain condition first ("Normal", or "Service Recommended" below 80%), then the capacity now against when new, as a bar and in watt-hours, and the charge cycles.
  - **Limit charging to 80%**, where the hardware supports it (the standard interface's charge thresholds).
  - **What the last sleep used** (from the owner's answer of 2026-12-23 on a comprehensive battery panel, T607): one row under the history, with how long it slept and the share it used. No row after a sleep on the charger, or before the first one. It needs the level read before and after each sleep, which nothing records yet (T379).
  - **On a desktop with no battery** (lean): the room is named "Power & Storage" and shows the power mode and sleep only; the battery's level, history, usage, health and limit are not there. The other way, an empty battery section saying there is none, adds a row that answers no question.
  - **What the computer cannot say** (the desktop coordinator, 2026-12-23; drawn in the entries "Settings: battery missing: …"). A missing figure is a missing row, never a zero and never an older value, and search does not offer the row either.
    - No battery: nothing about a battery on the page. Only this answer makes it the desktop's page.
    - No history yet: the live level, and one line in the graph's place that says it fills as the computer is used.
    - No health figure: its rows are left out. Capacity and charge cycles are each shown without the other.
    - Not known yet, or the battery cannot be read just now: said in words, with no reading. The history, what used it, the health and the charge limit wait with it; the power mode, the percentage in the menu bar and sleep stay, since they are preferences.
  - The data each needs from the base system, for its coordinator (the level over time is queued there as its own task; this design assumes it exists):
    - Level, charging state, time to empty or full: the kernel's power-supply interface, as a battery service reports it today.
    - A history of level and charging kept at least 10 days, a sample every few minutes and at each change, across sleep and restarts, readable by the user. Sleep and wake times, to draw the gaps.
    - Screen-on time: the compositor's display on and off, with times, kept as long.
    - Per-app energy, as an estimate: each app's processor time from its own control group (each Flatpak app runs in its own scope), its time on screen from the compositor, its background time; the rest counted as the system's. Kept per hour for 24 hours and per day for 10 days.
    - Health: capacity now against design capacity, and the cycle count, from the same interface, where the hardware reports them. Nothing shown where it does not.
    - Charge limit: the start and end thresholds, where supported, set by the battery service on Settings' behalf.
- **Storage**: the disk at a glance; erasing the computer; resetting your account. D25, spec 04 §10, D155, Q31.
  - **Where the space goes** (asked for by the owner, 2026-12-23: "good storage management (to understand what takes space, what apps, what files, what users, and so on)"). Not drawn in this round; its own task draws it (T802, with the figures from T803). It belongs to Storage's own page, one step in from the bar: apps, files, people.
  - **What the card says** (T802's design, from what T803 measured on 2026-12-23): what this person can still use, "212 GB available to you", and the disk's size apart from it. Never "free of 512 GB": the disk's own free space is handed to a signed-in person in advance, so a nearly empty disk reads as full.
    - The bar is this person's account and nothing else: Your Files, App Data, Free. File history is not in it, since nothing measures it yet.
    - A part that has not been measured is in "Everything Else", so the bar still adds up. With the growth not known, the headline says what is free now. When nothing can be read, the row is not there.

### Accessibility

- Screen reader, zoom, contrast, pointer size, reduce motion, captions, sticky keys. D42, Q27, spec 02 §12.

### Left out on purpose

- **No "General".** It is the catch-all every system grows (macOS's General has 15 pages). What was in it has a room by what it is: updates and About with backup, storage with battery, language with time, sharing with the network.
- **No "Ours" or "Connections" group labels** in the product: a label over a group of rooms is one more word to read and decides nothing.
- **No developer settings.** The dev environments (D152, Q150) have their own app.
- **No Control Center, Lock Screen, Desktop & Dock, Game Center or Siri-like panes** of their own: what they hold is in a room above, or does not exist here.
- **No per-device trackpad sets** in the first version (T271's lean).
- **No settings for the agent manager's own work** (models, projects): those live in the agent manager; Settings holds only what agents may reach.

## 2. How other systems group the same things

| What | macOS (System Settings) | GNOME (Settings) | Windows 11 (Settings) | iPadOS (Settings) | Ten rooms |
| --- | --- | --- | --- | --- | --- |
| Wi-Fi, Bluetooth | Two panes | Two panes | Network & internet; Bluetooth & devices | Two panes | Wi-Fi & Bluetooth |
| VPN, shares, Ethernet | Network; General ▸ Sharing | Network; Sharing | Network & internet | VPN under General | Wi-Fi & Bluetooth, one step in |
| Printers | Printers & Scanners | Printers | Bluetooth & devices | none | Wi-Fi & Bluetooth, one step in |
| Display size | Displays | Displays | System ▸ Display | Display & Brightness | Screen & Look |
| Light or dark, accent | Appearance | Appearance | Personalization ▸ Colors | Display & Brightness | Screen & Look |
| Wallpaper | Wallpaper | Appearance | Personalization ▸ Background | Wallpaper | Screen & Look |
| Dock, windows | Desktop & Dock; Control Center | Multitasking; Ubuntu Desktop | Personalization ▸ Taskbar; System ▸ Multitasking | Home Screen & Multitasking | Screen & Look, one step in |
| Sound | Sound | Sound | System ▸ Sound | Sounds | Sound & Notifications |
| Notifications, focus | Notifications; Focus | Notifications | System ▸ Notifications | Notifications; Focus | Sound & Notifications |
| Trackpad, mouse | Two panes | Mouse & Touchpad | Bluetooth & devices ▸ Touchpad, Mouse | General ▸ Trackpad & Mouse | Keyboard & Mouse |
| Keyboard | Keyboard | Keyboard | Time & language ▸ Typing; Bluetooth & devices | General ▸ Keyboard | Keyboard & Mouse |
| Language, region, time | General ▸ Language & Region; Date & Time | System ▸ Region & Language; Date & Time | Time & language | General ▸ Language & Region; Date & Time | Language & Time |
| Apps and their access | Privacy & Security; General ▸ Login Items; Storage | Apps | Apps; Privacy & security | Each app's own pane | Apps, Agents & Privacy |
| Online accounts | Internet Accounts | Online Accounts | Accounts ▸ Email & accounts | Mail ▸ Accounts | You & Accounts |
| You, other people | Your name; Users & Groups; Touch ID & Password; Lock Screen | System ▸ Users | Accounts | Your name; Face ID & Passcode | You & Accounts |
| Updates | General ▸ Software Update | System ▸ Software Updates (in GNOME Software) | Windows Update | General ▸ Software Update | Updates & Backup |
| Backup | General ▸ Time Machine | none (a separate app) | Accounts ▸ Windows Backup | Your name ▸ iCloud Backup | Updates & Backup |
| Battery, storage | Battery; General ▸ Storage | Power; System ▸ Storage | System ▸ Power & battery; System ▸ Storage | Battery; General ▸ Storage | Battery & Storage |
| Accessibility | Accessibility | Accessibility | Accessibility | Accessibility | Accessibility |
| About | General ▸ About | System ▸ About | System ▸ About | General ▸ About | Updates & Backup, linked |
| Top-level rows | about 33 | about 15 | 11 | about 30 before the apps | 10 |

### The faults of each, named

- **macOS**: too many top-level panes (about 33) in one undifferentiated list; General is a catch-all of 15 pages; one subject split across panes (you: your name, Users & Groups, Touch ID & Password, Lock Screen; desktop: Desktop & Dock, Control Center, Wallpaper); the sidebar's search is weak; long panes with sheets behind "Options…" buttons; names of technologies (AirDrop & Handoff, Login Items & Extensions).
- **GNOME**: plain and short, but System is a second catch-all, updates live in another app, backup in another app, and Apps hides the permissions that Privacy also shows only in part. Search finds panes, not settings.
- **Windows 11**: few top-level rows, but deep nesting (three and four levels) and the same thing in two places (the touchpad under Bluetooth & devices, typing under Time & language); the old Control Panel still behind some links.
- **iPadOS**: each app's pane at the bottom is clear (one place per app), but the list is about 30 rows before the apps, General is a catch-all, and accounts hide under the apps that use them.

### Battery history and health elsewhere

From public descriptions of current releases, not re-checked on each system:

- **macOS**: two ranges (24 hours, 10 days), the level with charging shaded and screen-on time under it. Health is one word, with the capacity a click away; the cycle count is in another app.
- **iOS**: the same two charts, and pressing an hour filters the list of apps by that hour, each with its time on screen and in the background. That is what makes "what drained it this afternoon" answerable.
- **Windows 11**: battery use by app, with time in use and in the background, sortable, over 24 hours or a week. Health and cycles are only in a command-line report.
- **GNOME**: the level, a choice to preserve the battery's health by limiting the charge, and little history; the graphs are in a separate tool.
- **KDE Plasma**: the most data: charge and rate history over a chosen span, capacity against design and the cycle count. It is in an information center, apart from the settings.

## 3. The test

58 things people open Settings for, in their own words, each with the setting that answers it and the words a person would scan for (`test-list.ts`). Each candidate is scored without search:

- **Steps**: one to open an area; one more if the setting is past the area's first screen or in a thing it only links to; one more for a row that leads further in.
- **Wrong first look**: the first area whose name holds one of the person's words is not the one with the setting.
- **No obvious place**: no area's name holds any of the words.

| What a person wants | Ten rooms | Home first | By what you want to do | As macOS does it (reference) |
| --- | --- | --- | --- | --- |
| Connect to Wi-Fi | 1 | 1 | 1 | 1 |
| Forget a network, or see its password | 3 | 3 | 3 | 2 |
| Pair headphones | 1 | 1 | 1 | 1 |
| Play sound through the headphones | 1 | 0 | 1 | 1 |
| Turn the alert sound down | 2 | 2 | 2, wrong first (Notifications) | 1 |
| Make the microphone louder | 2 | 2 | 2 | 1 |
| Change the wallpaper | 1 | 1 | 2 | 1 |
| Turn on dark mode | 1 | 1 | 1 | 1 |
| Make text bigger | 1 | 1 | 1, wrong first (Accessibility) | 1, wrong first (Displays) |
| Make everything bigger | 1 | 1 | 1, wrong first (Accessibility) | 1 |
| Arrange two monitors | 1 | 1 | 1 | 1 |
| Warmer colors at night | 2 | 2 | 2 | 1 |
| Change the screen's brightness | 1 | 0 | 1 | 1 |
| Change the accent color | 1 | 1 | 1, no obvious place | 1 |
| Tap to click | 1 | 1 | 1 | 1 |
| Reverse the scroll direction | 1 | 1 | 1 | 1 |
| Make the pointer faster | 1 | 1 | 1 | 1 |
| Add a keyboard layout | 2 | 2 | 2 | 2 |
| Use Control instead of Command | 1 | 1 | 1 | 1 |
| Turn off autocorrect | 2 | 2 | 2 | 1 |
| Change a keyboard shortcut | 2 | 2 | 2 | 2 |
| Change the system language | 1 | 1 | 2 | 2, no obvious place |
| Use a 24-hour clock | 1 | 1 | 2 | 2, no obvious place |
| Set the time zone | 1 | 1 | 2, no obvious place | 2, no obvious place |
| Stop an app's notifications | 1 | 1 | 1 | 1 |
| Do not disturb for an hour | 1 | 0 | 1 | 1 |
| Add a Google account | 1 | 1 | 1 | 1, no obvious place |
| Choose what an account fills (mail, calendar) | 1 | 1 | 1 | 1, no obvious place |
| Change my password | 1 | 1 | 1 | 1, wrong first (Users & Groups) |
| Change my name or picture | 1 | 1 | 1 | 1, wrong first (Users & Groups) |
| Add a family member | 1 | 1 | 1 | 1 |
| Ask for the password after sleep | 1 | 1 | 1 | 1 |
| Check for an update | 1 | 0 | 1 | 2, no obvious place |
| Go back after a bad update | 1 | 1 | 1 | 2, no obvious place |
| Join the beta | 2 | 2 | 2 | 2, no obvious place |
| Set up a backup to a drive | 1 | 0 | 1, wrong first (Battery & Storage) | 2, no obvious place |
| Get back a deleted file | 1 | 1 | 1 | 2, no obvious place |
| See which apps can use the camera | 1 | 1 | 1, wrong first (Apps & Agents) | 1 |
| Stop an app from starting at sign-in | 2 | 2 | 2 | 3, wrong first (Users & Groups) |
| Uninstall an app | 2 | 2 | 2 | 3, no obvious place |
| Let an app reach a folder | 2 | 2 | 2 | 3, wrong first (Privacy & Security) |
| Change the default browser | 2 | 2 | 2 | 2, no obvious place |
| Limit what agents can reach | 1 | 1 | 1 | 2 |
| See how much disk is left | 1 | 1 | 1 | 2, no obvious place |
| Find what drains the battery | 1 | 1 | 1 | 1 |
| See what drained my battery this afternoon | 1 | 1 | 1 | 1 |
| Is my battery worn out? | 1 | 1 | 1 | 1 |
| Turn the screen off sooner | 2 | 2 | 2, wrong first (Battery & Storage) | 1 |
| Why is the fan on? | 1 | 1 | 1 | 1 |
| Which version is this? | 2 | 2 | 2 | 2, no obvious place |
| Turn on the screen reader | 1 | 1 | 1 | 1 |
| Reduce motion | 1 | 1 | 1 | 1 |
| Connect to a shared folder on a NAS | 2 | 2 | 2, no obvious place | 1 |
| Add a printer | 2 | 2 | 1 | 1 |
| Make the dock smaller | 2 | 2 | 2, no obvious place | 1 |
| Connect to a VPN | 3 | 3 | 2, no obvious place | 2 |
| Erase the computer to sell it | 2 | 2 | 2 | 2, wrong first (Privacy & Security) |
| Save battery | 1 | 0 | 1 | 1 |
| **Steps in all (mean)** | **79 (1.36)** | **73 (1.26)** | **81 (1.40)** | **81 (1.40)** |
| **Within one step** | **39 of 58** | **39 of 58** | **36 of 58** | **38 of 58** |
| **Wrong first look** | **0** | **0** | **6** | **6** |
| **No obvious place** | **0** | **0** | **5** | **14** |

**The caveat.** The look-words and the rooms were written by the same agent, so the zeros are partly by construction. The test needs a hallway test with people who have not seen it: give them the 58 sentences and watch where they click first. The reference's steps are understated: our panes are flatter than macOS's, which put many of these behind tabs, sheets and "Options…" buttons.

What the test changed on the way: "Ask for the password after sleep" first went to Apps & Privacy, so You's password row is linked there; "Which version is this?" moved About into Updates & Backup; "Turn the screen off sooner" moved that setting from Battery to Display; dock, printer, VPN and shared folders had no obvious place until each room's row said what is inside it (the second line in the sidebar). That line is now written by hand to fit one line, naming what the room's title does not already say (owner, 2026-12-22: "Sidebar is too messy. No item should have a subtitle that takes two lines."): the ten rooms' count did not move; By what you want to do lost five of its places, its shorter lines naming less.

### The candidates

- **A. Ten rooms** (the lead): a sidebar of ten areas, each row with one line under its name saying what else is inside; search at the sidebar's top; the page beside it runs the window's full height, as in Messages, with Back and the page's name on the line of the window's lights.
- **B. Home first**: the same ten rooms, but the window opens on a home page that is also the search page: what is used every day, live (Wi-Fi, Bluetooth, volume, where sound goes, brightness, Do Not Disturb, power mode), then what needs a look (the update, the last backup), then the ten rooms to go into, with Back. Fewest steps; one more step to move between rooms.
- **C. By what you want to do**: areas named by the goal (Connect, See & Hear, Type & Point, Keep Safe, Apps & Agents...). Six wrong first looks: goals overlap (is the alert sound "See & Hear" or "Notifications"?).
- **Reference: as macOS does it**: macOS's organization filled with our settings, so the comparison is of organizations, not contents.

Where agents sit: A and B, in "Apps, Agents & Privacy" (their name in the room's name); C, in "Apps & Agents"; the reference, linked from Privacy & Security. In every one, typing "agents" finds them first.

## 4. Search

Search is the first way in, not a last resort.

- **Typing anywhere** in the window, with nothing clicked, goes into the search field. Escape clears it; Return opens the first result.
- **Instant**: every key filters. A scan of the whole index (about 150 settings) takes 0.1 to 0.6 ms on the development machine; no index structure is needed at this size.
- **What is matched**: every word typed must begin a word of the setting's title, its other words, or its thing's name. Title words weigh most, then other words, then the thing; a phrase that matches from the start weighs more.
- **Other words**: synonyms ("dark" finds Light or Dark), other systems' names ("rollback", "time machine", "taskbar", "startup"), and the task in a person's words ("bigger text" finds Text Size; "ctrl" finds Shortcut Key).
- **A result** says where the setting lives in this organization (Screen & Look › Appearance). A switch turns in the result itself. Anything else opens its pane, scrolled to the setting and marked with a tint until the next press.
- **Places** (things whose own name answers) come first, as rows to go to.

What the real app's index needs from each pane: for every setting, a stable id, its title, its description, its other words (synonyms, other systems' names, task phrases, all translated with the rest of the strings), the thing and group it belongs to, its control's kind (so a result can be live), and how deep it is (so Return can open the right page). Panes register these at build time; nothing is scraped from the screen. Searching in a language other than English matches that language's words and also the English ones (a person reading an English guide).

## 5. Icons

What the canvas entry "Settings: area icons (compare)" proposes:

- **A (the lead)**: a white solid glyph on a tile of the area's color, lit from above: the app icons' chosen direction (T224, direction C) made small, in its palette. Rounder and richer than line icons, which the owner found dated.
- **B**: the icon set's line glyphs in the text color, no tile (GNOME's way).
- **C**: line glyphs in the area's color, no tile.

The icon set (Lucide outlines, 93 with filled twins) lacked solid forms for 16 areas. An outside drawing model drew them from a prompt that named nothing of this project (Wi-Fi, Bluetooth, display, keyboard, trackpad, hand, drive, accessibility, backup, update, appearance, language, accounts, printer, agents, power); each SVG was read as untrusted text (only `svg` and `path` elements, no scripts, no references, no images). 13 are used (Wi-Fi is the shared set's own drawing since T676, with the weaker signals for the list of networks); they live in `glyphs.ts` for the round and would move into the icon set if A is chosen. Where neither a filled twin nor a drawn glyph exists (VPN, Dock), the line glyph is used on the tile; those want drawing too.

## 6. The open choices

For the owner, with the lean:

1. **The organization**: Ten rooms (lean), Home first, or By what you want to do. Lean: Ten rooms, with B's "every day" group considered as the first screen when no room is chosen.
2. **The rooms' names**: "Apps, Agents & Privacy" and "You & Accounts" are the longest; "Screen & Look" is the least usual. Lean: keep, pending the hallway test.
3. **The pane's layout**: panels (lean) or the classic form.
4. **The area icons**: A (lean), B or C.
5. **Where the notices go**: (a) a row of About This Computer inside Settings, reached from the system's About window too (lean: one page, two ways in, and search finds it); or (b) only in the system's About window, outside Settings. Placed, not designed, until the owner picks.

Open, not for this round (the coordinators take it up once the organization is chosen):

- **Where settings are stored**: one file per area under the user's config folder, watched by the services that apply them (spec 04 §9.3), or one file for all (Q133). The touchpad pipeline's lean is a file the compositor watches (T271).

## 7. What the standard settings panel must hold (input to T279)

Built locally in this prototype, plainly marked, and not added to the component library:

- **Form group** (`formGroup.tsx`): a titled group of rows on a rounded panel, with an optional footnote under it. (T279: group box, sections.)
- **Form row** (`formRow.tsx`): label, optional description, control at the end; a hairline between rows; at least 40 pt tall; a wide variant with the control under the label; a classic-form variant with a label column ending against the control. (T279: form rows, labeled content.)
- **Marked row**: the tint a search result leaves on the setting it opened, until the next press.
- **Rows that lead somewhere** (`itemRows.tsx`): icon or tile or initials, title, detail, value, chevron; also with a switch or a button at the end. (T279: list in a form, disclosure.)
  - The same rows for a list as long as the person's own (every app, the largest files, every network known): only the rows in view are drawn, while the group keeps its look, and its heading and footnote scroll with it. The prototype's groups are short and draw every row. `<VirtualList>` can already hold such a row; what is missing is the group around it. (Found by T802.)
- **Status header** (`statusPanel.tsx`): a large tile, a headline that may turn to the danger color, a detail, an optional meter and one action. For update, backup and battery.
- **Picture choices** (`pictureChoices.tsx`): a row of pictures with labels, the chosen one framed in the accent. For light or dark, the wallpaper.
- **Step chooser** (`scaleChooser.tsx`): a few steps shown as samples, with words at the two ends, no number. For the display's size.
- **Swatches** (`accentChooser.tsx`): the accent's colors, the chosen one ringed.
- **Slider with words at its ends** (in `settingRow.tsx`): Quieter and Louder, Dimmer and Brighter. (Controls inventory: slider labels.)
- **Destructive button** (`DangerButton` in `settingRow.tsx`): the danger color on a neutral button, apart at a pane's end, always asking in a dialog with large controls. (Controls inventory: destructive button, confirmation dialog.)
- **Storage bar** (`storageBar.tsx`): a segmented bar with its key, under a headline and a quieter figure at its end.
- **Bar chart** (`barChart.tsx`): bars from the start of a span to its end, in a few tones, a scale's words at the end, words under the bars, units that can be pressed to select. The framework has no chart component; it was built from views. Whether a small chart belongs in the library (bars, a level over time, selection, a key) is for T279 and the coordinator: Settings needs it for the battery and could use it for storage and network use; no other app needs one yet.
- **Showing a marked setting**: a search result opens its pane with the setting marked, but the framework can scroll a scroll area only to its start, its end or a template list's row, not to any element; so a result far down a pane is marked but not brought into view. A way to scroll to an element is needed.
- **Person card** (`personCard.tsx`): a picture or tile, a name, a few lines, one action. For you, an app, this computer. (T279: an about panel.)
- **Value row**: a value and a chevron at the end, for a setting that is chosen on the next page.
- **Not needed in this round**: stepper and number field (no setting here wants a number typed; D208 rules it out for the display), disclosure group (a row that leads in did the work).
- **The window**: a settings window with a sidebar, search at its top and typing anywhere going into it; the same scene opened by Command-comma in an app for its own preferences (controls inventory: app-preferences window).
