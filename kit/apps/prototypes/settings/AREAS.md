# Settings: the map of areas (T372)

The design of the Settings app, for the first design round. Nothing here is decided: it is what the prototype beside this file shows, and the choices put to the owner.

The owner's words that set the direction (2026-12-22):

> I find the macOS settings utterly confusing. We need to really find a way to crack a simpler organization structure and layout that makes it truly easier for people to find what they're looking for. Also: great, fast search.

So other systems are a reference here, not a model. The organization is chosen by a test (below), and search is the first way in.

The data behind every table is code, so the map, the canvas notes and the prototype cannot drift apart:

- `catalog.ts`: every setting (168), grouped into 34 things (Wi-Fi, Display, Backup...).
- `structures.ts`: the candidate organizations, as lists of areas holding things.
- `test-list.ts`: the 57 things people open Settings for, and the scoring.
- `search.ts`: the index and the search.

## 1. The areas

The leading candidate, "One subject an area": the person's own account first, then fifteen more areas in plain words, each about one subject, in six groups with no title. An area of several parts has a tab for each; §3, "Four ways to show an area's parts", has the other ways. Every setting has one home but the typing languages, which have two, and no page links to another: search is the other way in.

A list without an end (networks, devices, apps, users) is the last section of its page, with what a person does to it (add, pair) above (owner, 2026-12-27: "In general unbounded lists should only be used in the last section of a page.").

How it came to this:

- It replaced the "Ten rooms" of the first five iterations after the owner's answer of 2026-12-23: "I'm not sure that all these groupings fully make sense. Get some review from other agents to tighten it up a little bit." What the reviewers did, and what moved, is in §3, "The groupings, reviewed".
- Its order and its names follow the owner's answer of 2026-12-26: "accounts might need to be first, with maybe your own account info being very first like on mac", and "Grouping updates and about can make sense, but I might call it "System & Updates" instead. Also, too many items have "X & Y", let's see if we can find title that encompass both for more clarity." Which words hold was tried: §3, "Shorter names".
- The accounts were parted after the owner's answer of 2026-12-27: "The grouping of internet accounts + local accounts makes no sense. Let's separate accounts and other users. Accounts can maybe be made part of Your Account.", and starting over has one place: "Two different pages have "start over". It should probably be in system & updates."
- The owner's answer of 2026-12-28 ("This is going in the right direction.") moved the rest: apps in two tabs, all of the agents' settings, the battery's health apart, the typing languages on a tab, no shortcuts at the end of a page, and System & Updates in two areas.
- The owner's answer of 2026-12-29 made "Account" one area with the other users on its third tab, made System & Updates **Maintenance**, which opens on Updates, put the typing languages on two pages, took every shortcut out, and asked for search at the top of the window, a Screen page that follows what is connected, and Agents' third tab anew (§3).
- The owner's answer of 2026-12-30 (of iteration 12) asked for how often a backup is made, one System tab for About and Start Over, and another Power page for a computer with no battery. Agents had no third tab for that round; later that day the owner asked for one for spending and limits.
- The owner's answer of 2026-12-31 asked for one line under a row or a section unless there is a strong reason (File History), the library's standard sidebar, tabs that stay over a long page, a wallpaper change that fades, and no spending tab for agents: a sum and the shared limit on the main page, the rest on each agent's own page.

"Where it lives today" names the decision, spec or task that owns the setting in our system. "Not yet" means nothing exists to set.

### Account

"We could maybe try something where we it only says "Account", and Other users is the 3rd tab in there." (owner, 2026-12-29). In the sidebar it is a row like the others (with their initials where an area has its tile).

- **You**: name, picture, password, how you sign in (password, fingerprint), asking for the password after sleep (Q65, spec 34 §6). The accounts service exists (os/accounts, spec 26). Automatic sign-in has no product spec; shown "Not Available". **Sync** is shown as "Coming Soon", with nothing to press (owner, 2026-12-28).
- **Internet Accounts**: accounts that fill Mail, Calendar and Contacts (an Apple, Google or work account), and which of those each fills. A section at the end of You, with no tab of its own (owner, 2026-12-30: "Let's have internet accounts be at the end of You."). D92, spec 17, D149, D150, Q148, Q208, Q209.
- **Other Users**: the other accounts on this computer and their kind (administrator, standard, with limits), and adding one. D111, D112, D128, D131, D158.

### Network

- **Wi-Fi**: on or off, known networks, then the networks in range. No password can be shown for a known network, and nothing decides whether to ask before joining a new one: the system has neither (T898, T1919), so neither is offered. Today: system-wide network settings (D35, secrets hidden from users); the network stack is still to be settled (T197: systemd-networkd and NetworkManager disagree). Not yet settable.
  - **Help With Public Wi-Fi** (T2159; "way too technical" as Check for Sign-In Pages, owner, 2026-12-29): on at first. One short line says what it does (owner, 2026-12-30: the longer one was too long). That it asks a small server of ours (D453) is no longer said on the row. Where the choice cannot be read, it is said to be unknown and the automatic checks wait; it never reads as Off (the entry "Settings: sign-in pages missing: cannot be read").
- **Other Connections**: the wired connection, proxy, then Remote Access: VPN (per user, D35) and **Reach Your Devices From Anywhere** (a mesh network such as Tailscale, so that your computers and phones reach each other wherever they are; it was "Private Networks"; not decided, Q151), then shared folders on the network (D169, Q164). None is built.

### Devices

- **Bluetooth**: on or off, devices, pairing. Not yet.
- **Printers**: printers and scanners. CUPS, `~/config/printers`, Q157. Not yet.

### Screen

- **Display**: size in five steps from larger text to more space, with no number to type (D208). How it is drawn is not a setting: apps draw at the exact scale, and drawing larger then shrinking stays behind the compositor's switch for comparisons (the owner on T292, 2026-12-22: "Let's do exact for now" and "No need to expose in settings though."; D208's refinement). Brightness, warmer colors at night (D210), and the text's size beside the display's (two of three reviewers sorted it there). Turning the screen off is with sleep, in Battery. The X11 per-app 2x switch (D208) is one step in.
  - **Adjust Brightness Automatically** (D300, T601; its value: T1137) is one switch for the screen and the keyboard's light together, on by default. The owner, 2026-12-24, answering T601: "Also, we'll have a setting to disable automatic brightness. Also: we'll remember keyboard brightness per user."
    - A level set by hand holds until the light in the room changes a good deal; then it follows the room again.
    - Where the light cannot be read, the row is not there, and brightness by hand stays (the entry "Settings: screen missing: no light sensor").
    - What the row shows follows `brightness.automatic` (`kit/packages/system/README.md`). No service, or a computer that cannot: no row. The service away for a moment: the row stays, disabled, and never reads as Off.
    - A change that was refused leaves the switch at the saved value, and "Couldn’t save this change." stands in the line's place until the next change, as for Update Apps Automatically.
    - The line under the title says "any keyboard light", so that it is true on a computer whose keyboard has none.
    - The service also keeps the keyboard's idle time. It is not offered here, since the owner asked for the one switch.
- **One screen, and several** (T985): three ways to choose from, each live, in §3, "The Screen page".
  - With several, the screens are dragged to where they stand. An outline shows where one lands: always touching another, never over it, lined up when near. The same can be said in words (Position), for those who do not drag.
  - Each screen has its size, rotation, brightness, refresh rate and color. All of them share the text's size and the warmer colors at night.
  - The menu bar is on every screen, with no row for it (owner, 2026-12-29: "let's default to yes"); the dock is on the main one.
  - **Not decided or not built**: a screen that shows the same as another (nothing plans it), and what returns when a screen is connected again (T985). The rows are there to be judged, not promised.

### Appearance

- **Theme**: automatic, light or dark, in that order (owner, 2026-12-30), as three pictures of this desktop that share the row's width and follow the wallpaper and the accent; the accent (D62: configurable); scroll bars; translucency. Apps read these through the settings portal (T340).
- **Wallpaper**: the desktop and the lock screen side by side; the same picture on both or one each; the lock screen's blurred or not; a picture of one's own; then the photos, sorted by main color, and five drawn collections (Landscapes, Sea and Sky, Cities, Up Close, Colors), each a row that scrolls sideways and fades where there is more. D80.
  - The owner asked for real photos (2026-12-28: "Let's pull from Unsplash for actual photos (all 5k and then normalized size before bundling)."). The pictures in this round are drawn stand-ins: the site's rules for automated readers do not allow an agent to fetch from it, so where the photos come from is the owner's to say.
  - The site's license, as its page puts it: free to use, commercial use included, with no permission or credit needed; not to be sold unchanged, nor compiled into a similar or competing service. It says nothing of bundling with a system, so that is to be settled before any ships.
  - The page shows the photos that `build/wallpapers/manifest.json` lists, a folder that is not in the repository; with none it says "No photos yet".
- **Dock & Windows**: the dock's size and place (D151, Q149), window snapping and tiling (D172, Q167), the menus (D202), hot corners. Not yet settable.

### Sound

- **Output** (where sound plays, its volume), **Input** (the microphone, its volume, in the same order) and **Alerts**, each with its title. D192, Q178. Not yet.

### Notifications

- **Notifications**: Do Not Disturb, quiet hours, each app's notifications, previews, on the lock screen. D207, D210, D190. Not yet.

### Keyboard & Mouse

- **Trackpad**, and **Mouse** on a tab of its own: tap to click, scroll direction, pointer and scroll speed, secondary click, tap and drag, gestures; the mouse its own set. D200, T369, T370, and the touchpad pipeline's list (T271, below).
- **Keyboard**: shortcuts, key repeat, Caps Lock. Whether shortcuts take Command or Control follows the keyboard, with nothing to choose (owner, 2026-12-28: "By Keyboard should just be auto."; T094, D111).
- **Help While Typing**, on the Keyboard tab (owner, 2026-12-30: "let's integrate typing into keyboard. Only three tabs."): autocorrect, capitals, learned words, dictation (D216, T343; D146, Q145; D147).
- **Languages You Type In**, each with its layout or its typing method (D262, D263, xkb, T332), is the last section of the Keyboard tab and of Language & Time's Language tab (owner, 2026-12-29: "let's just duplicate the "languages you type in section" in both "Keyboard" and "Language & Time", at the end in both cases."). One set of values; search finds it once, with the keyboard.
- **Keyboard light** (D300, T601): no settings of its own. Its level is on the keyboard's keys and is remembered for each person; it goes off after 30 seconds without a key or a touch. It follows the room with the screen's brightness, under one switch in Screen, which search finds from "keyboard light".

The touchpad pipeline's draft list (T271, not yet seen by the owner), all applied live by the compositor: natural scrolling (on by default, owner, 2026-12-15); tap to click; tap and drag; drag lock; secondary click by two fingers or a corner; three-finger drag; tracking speed; scroll speed; glide after lifting (on); disable while typing (on); ignore the touchpad when a mouse is connected (off); gestures each on or off (pinch, rotate, smart zoom, swipe between pages, swipe between desktops and show all windows); force-sensing touchpads only: click strength, force click, silent clicking. One set for all touchpads of a user, the mouse its own. The prototype shows the first of these; the rest go into "All Trackpad & Mouse Settings".

### Apps

- Two tabs: **Installed**, the list of apps alone, and **Defaults** (owner, 2026-12-28: "Separate "apps" into two tabs, with the first one having the app list.").
- **Installed**: each installed app (Flatpaks, D21, D24, D26) with its own page: what it can use (camera, microphone, files, notifications), opening at sign-in, its size, reset, uninstall. No switch to keep an app running in the background (the owner, 2026-12-30, on T498: "Apps are not allowed to run in background in Rouge without either a window or a status icon."). One place to change your mind (D143). **Defaults**: the common choices (browser, mail, PDF) and a searchable list of every file type, so a default is changed without finding a file first; Files can change a default too (owner, 2026-12-23, answering T572: option 1). Apps must be able to open Settings at a default's own row to invite the person to change it (the owner, the same answer: "We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app."): the invitation's contract is T646 (kit), the Settings side T645 (apps). Its page name is `apps.defaults`, with an optional kind of file (`kit/docs/proposals/settings-links.md`), and it never names an area. So the Default Apps group needs an id of its own, a page a link can open, and a way to bring one row of its list into view, wherever the group sits. Not drawn in this round: the list is a row that leads in. D184, D190, D196, D204; the Flatpak permission ceiling is built (T255, T256).
- **Updates** (spec 03 §7, D170, Q165, T112, D143): with the apps since 2026-12-26. They were under Updates; all three reviewers looked in Apps once that area was called System & Updates.
  - **Update Apps Automatically** (T852; on by default, D410) is the apps' switch, Software included (D552: the app for finding apps), and separate from the system's own updates. The update service keeps its value, so a press is not yet the answer. Drawn in the entry "Settings: updating apps automatically":
    - The line under the title says the state in the description's place, so the row keeps its height: saving, not saved (the switch goes back), checking what was saved after a lost reply. While it is saved or checked the switch takes no press.
    - A setting that cannot be read is not Off: there is no switch, the line says that automatic updates are paused, and Turn Off and Turn On are offered with neither chosen. With no service there is no switch either, and one button, Check Again.
    - **Update Apps While You’re Away** under it is part of it: off, unreadable or not settled pauses every automatic app update (the apps coordinator, 2026-12-23). Its switch then takes no press and keeps showing its own choice; changing the first never writes the second. The update service has only the first switch so far, so this second one is a proposal. Updating an app by hand is separate from both.
    - A search result turns the switch itself only when its value is known and it can be changed; otherwise it leads to the row.
    - "Saving…" should appear only when a save takes long enough to be noticed: for the real one to settle.

### Agents

Two tabs: Accounts and Access (§3, "Agents' spending"). Nothing of this area is built. Specs: 05, 38; Q20 to Q22, Q29, Q64.

- **Accounts**: the way into the Agents app; which account a new agent uses and what happens as one nears its limit; then the accounts, with adding one in their section (owner, 2026-12-29: "Add an agent should be closer to the actual accounts."), each with the program, the address and what is used of it. A figure the provider does not give is said to be not known (D512; what happens at the limit is open, T746). One that is signed out has the way back in.
- **Access**: your files (D23), the internet, sending code out; then what no choice changes: asked each time before something that cannot be undone or that goes to someone else, and never the passwords, terminals and these settings (D437); the one key that stops them all (D437; which key is a proposal); then each app, asked for once (D437).
- **Usage** (a proposal; owner, 2026-12-31): on the Accounts tab, what was spent over all, the one monthly limit for all agents, and when to be told. At a limit agents stop and ask. Money counts only what is paid by use.
- **An agent's own page**, a step in from its row (the only list of agents): what it spent this month and its own monthly limit, or, on a plan, how much of the plan is used, when it starts again and where to stop; how it is paid; signing out.

### Privacy

- What apps can use, by kind: the same permissions as on each app's page (camera, microphone, screen recording, location, files): one truth, two ways in. The camera and microphone light, which cannot be turned off (D85, D173). Signing in with apps (D173: off by default). The system's integrity (D102, D103, spec 21 §6.9: four states). Reports (D138, Q129).
- **Your files and passwords**: your folder's encryption and recovery key (D22, D28, D120), saved passwords (Q180, D196). They were under You; all three reviewers put them here.

### Battery

- Three tabs on a computer with a battery: **Usage** (the level now, the power mode, the level over time, what the last sleep used, and the apps last), **Health** (condition, capacity, cycles, the charge limit) and **Sleep** (owner, 2026-12-28: "I might have usage in the first screen, with the mode, and apps at the bottom, and have health in its own tab.").
- **Battery**: level and time left; the battery over time; what used it; its health; a charge limit; the power mode. D119, D135, D165, D166, spec 22. The owner asked for the history and the health (2026-12-22: "on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware").
  - **Now**: drawn as Storage's bar is (owner, 2026-12-30: "The battery bar should look more like the storage bar."): the words, one bar of the charge and what is used up, and what each color is under it.
  - **Over time**, two ranges. The last 24 hours: the level every half hour, charging periods in a lighter green, low in amber, and the minutes the screen was on each hour under it. The last 10 days: the battery used each day (100% is one full charge) and the hours the screen was on. Pressing an hour or a day selects it in both charts.
  - **What used it**, for the range or the hour chosen: each app with its share and what it did (on screen, in the background, with the camera), then the share no app can be given, said plainly as "The Screen and the System". A footnote says these are estimates.
  - **Health**, where the hardware reports it: a plain condition first ("Normal", or "Service Recommended" below 80%), then the capacity now against when new, as a bar and in watt-hours, and the charge cycles.
  - **Limit charging to 80%**, where the hardware supports it (the standard interface's charge thresholds).
  - **What the last sleep used** (from the owner's answer of 2026-12-23 on a comprehensive battery panel, T607): one row under the history, with how long it slept and the share it used. No row after a sleep on the charger, or before the first one. It needs the level read before and after each sleep, which nothing records yet (T379).
  - **On a computer with no battery** (the entry "Settings: Power, on a computer with no battery"): the area is named "Power" and is one page.
    - Kept: the power mode, turning the screen off, and sleep (one time each, not apart for on battery and plugged in).
    - Gone: the battery's bar, history, usage, health, charge limit, percentage in the menu bar, and the lid.
    - Added, none of it built or decided: what the power button does, waking for network access, and starting up after a power cut.
    - Not drawn: a desktop computer with a UPS has a battery that runs out. It would keep the desktop's page and gain a section for the UPS: its charge, the time left, and when to shut down. A battery-powered mouse or keyboard does not make the computer one with a battery: its charge belongs beside it in Devices.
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
- **Sleep**: when the screen turns off, when the computer sleeps, the lid. One place for the three, on a laptop and on a desktop. Times apart on battery and plugged in, 10 and 30 minutes to sleep (D430); a closed lid stays on only with a monitor and the charger (D427).

### Storage

- **Storage**: the disk at a glance. D25, spec 04 §10.
  - **Where the space goes** (asked for by the owner, 2026-12-23: "good storage management (to understand what takes space, what apps, what files, what users, and so on)"). Not drawn in this round; its own task draws it (T802, with the figures from T803). It belongs to Storage's own page, one step in from the bar: apps, files, people.
  - **What the card says** (T802's design, from what T803 measured on 2026-12-23): what this person can still use, "212 GB available to you", and the disk's size apart from it. Never "free of 512 GB": the disk's own free space is handed to a signed-in person in advance, so a nearly empty disk reads as full.
    - The bar is this person's account and nothing else: Your Files, App Data, Free. File history is not in it, since nothing measures it yet.
    - A part that has not been measured is in "Everything Else", so the bar still adds up. With the growth not known, the headline says what is free now. When nothing can be read, the row is not there.
- **Backup**: as simple as Time Machine: how often (every hour, every day, every week or manually; owner, 2026-12-30) and its destinations (a disk, a server or an online store), the last backup and the next, none when manually, restore. D100, D116 (restic, to a drive or S3), D126; file history on this disk is not a backup and is said so (D115: a snapshot every 15 minutes, kept 14 days). Spec 20 proposes this page.

### Maintenance

Two tabs: **Updates**, first (owner, 2026-12-29: "Let's go with the maintenance option that starts on Updates."), and **System**: this computer, then Start Over at the end under its own title (owner, 2026-12-30: "let's try combining start over and about in a System tab"). No area's name holds "update" or "version", so the test counts those as looked for nowhere; search finds them.

- The system's update (an image, applied at the next restart), installing automatically, going back to the previous version (D185: Settings offers it), the channel (Q36; D112: administrators change it; for anybody else it is grayed, and a tooltip says why). `rouge-update` is built; its timer is not enabled.
- **About**: name, model, version, serial number, and **Notices**: the licenses and attributions of the software and data the system ships (owner, answering T343, 2026-12-22: "We'll have a page in the settings, or about or something with all the notices."; D221). Where it sits is an open choice (§6); the prototype places it as a row here, and search finds it from "licenses", "open source", "legal", "credits", "attribution".
- **Start Over**: resetting your settings, erasing the computer, each with its icon (owner, 2026-12-28: "I liked when the "start over" options had an icon."). D155, Q31. It is here only.

### Language & Time

- **Language** (language, region, formats, first day of the week, units) and **Time** (time zone, 24-hour clock, setting the time). A system language one does not type in yet offers its keyboard, with one press.
- D154, Q153, D95, D217, spec 04 §5. Not yet.

### Accessibility

- Screen reader, zoom, contrast, pointer size, reduce motion, captions, sticky keys. D42, Q27, spec 02 §12.

### Left out on purpose

- **No "General".** It is the catch-all every system grows (macOS's General has 15 pages). What was in it has an area by what it is: About with starting over, updates alone, storage with backup, language with time, sharing with the network.
- **No "Ours" or "Connections" group labels** in the product: a label over a group of areas is one more word to read and decides nothing. A gap between the groups is enough.
- **No developer settings.** The dev environments (D152, Q150) have their own app.
- **No Control Center, Lock Screen, Desktop & Dock, Game Center or Siri-like panes** of their own: what they hold is in an area above, or does not exist here.
- **No per-device trackpad sets** in the first version (T271's lean).
- **No settings for the agent manager's own work** (models, projects): those live in the agent manager; Settings holds only what agents may reach.

## 2. How other systems group the same things

| What | macOS (System Settings) | GNOME (Settings) | Windows 11 (Settings) | iPadOS (Settings) | One subject an area |
| --- | --- | --- | --- | --- | --- |
| Wi-Fi, Bluetooth | Two panes | Two panes | Network & internet; Bluetooth & devices | Two panes | Network; Devices |
| VPN, shares, Ethernet | Network; General ▸ Sharing | Network; Sharing | Network & internet | VPN under General | Network |
| Printers | Printers & Scanners | Printers | Bluetooth & devices | none | Devices |
| Display size | Displays | Displays | System ▸ Display | Display & Brightness | Screen |
| Light or dark, accent | Appearance | Appearance | Personalization ▸ Colors | Display & Brightness | Appearance |
| Wallpaper | Wallpaper | Appearance | Personalization ▸ Background | Wallpaper | Appearance |
| Dock, windows | Desktop & Dock; Control Center | Multitasking; Ubuntu Desktop | Personalization ▸ Taskbar; System ▸ Multitasking | Home Screen & Multitasking | Appearance |
| Sound | Sound | Sound | System ▸ Sound | Sounds | Sound |
| Notifications, focus | Notifications; Focus | Notifications | System ▸ Notifications | Notifications; Focus | Notifications |
| Trackpad, mouse | Two panes | Mouse & Touchpad | Bluetooth & devices ▸ Touchpad, Mouse | General ▸ Trackpad & Mouse | Keyboard & Mouse |
| Keyboard | Keyboard | Keyboard | Time & language ▸ Typing; Bluetooth & devices | General ▸ Keyboard | Keyboard & Mouse |
| Language, region, time | General ▸ Language & Region; Date & Time | System ▸ Region & Language; Date & Time | Time & language | General ▸ Language & Region; Date & Time | Language & Time |
| Apps and their access | Privacy & Security; General ▸ Login Items; Storage | Apps | Apps; Privacy & security | Each app's own pane | Apps; by kind in Privacy |
| Internet accounts | Internet Accounts | Online Accounts | Accounts ▸ Email & accounts | Mail ▸ Accounts | Account |
| You, other people | Your name; Users & Groups; Touch ID & Password; Lock Screen | System ▸ Users | Accounts | Your name; Face ID & Passcode | Account |
| Updates | General ▸ Software Update | System ▸ Software Updates (in GNOME Software) | Windows Update | General ▸ Software Update | Updates |
| Backup | General ▸ Time Machine | none (a separate app) | Accounts ▸ Windows Backup | Your name ▸ iCloud Backup | Storage |
| Battery, storage | Battery; General ▸ Storage | Power; System ▸ Storage | System ▸ Power & battery; System ▸ Storage | Battery; General ▸ Storage | Battery; Storage |
| Accessibility | Accessibility | Accessibility | Accessibility | Accessibility | Accessibility |
| About | General ▸ About | System ▸ About | System ▸ About | General ▸ About | Maintenance |
| Top-level rows | about 33 | about 15 | 11 | about 30 before the apps | 18 |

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

57 things people open Settings for, in their own words, each with the setting that answers it and the words a person would scan for (`test-list.ts`). Each candidate is scored without search:

- **Steps**: one to open an area; one more if the setting is on another tab than the first (on one page: past its most used groups), or in a thing the area only links to; one more for a row that leads further in.
- **Wrong first look**: the first area whose name holds one of the person's words is not the one with the setting.
- **No obvious place**: no area's name holds any of the words.

| What they want | One subject | Home first | By intent | As macOS does it |
| --- | --- | --- | --- | --- |
| Connect to Wi-Fi | 1 | 1 | 1 | 1 |
| Forget a network | 2 | 2 | 2 | 2 |
| Pair headphones | 1 | 1 | 1 | 1 |
| Play sound through the headphones | 1 | 0 | 1 | 1 |
| Turn the alert sound down | 1 | 1 | 2, wrong first (Notifications) | 1 |
| Make the microphone louder | 1 | 1 | 1 | 1 |
| Change the wallpaper | 2 | 2 | 2 | 1 |
| Turn on dark mode | 1 | 1 | 1 | 1 |
| Make text bigger | 1 | 1 | 2, wrong first (Accessibility) | 1 |
| Make everything bigger | 1 | 1 | 2, wrong first (Accessibility) | 1 |
| Arrange two monitors | 1 | 1 | 1 | 1 |
| Warmer colors at night | 1 | 1 | 2 | 1 |
| Change the screen's brightness | 1 | 0 | 2 | 1 |
| Change the accent color | 1 | 1 | 1, no obvious place | 1 |
| Tap to click | 2 | 2 | 1 | 1 |
| Reverse the scroll direction | 2 | 2 | 1 | 1 |
| Make the pointer faster | 2 | 2 | 1 | 1, wrong first (Mouse) |
| Add a keyboard layout | 1 | 1 | 2 | 1 |
| Turn off autocorrect | 1 | 1 | 2 | 1 |
| Change a keyboard shortcut | 2 | 2 | 2 | 2 |
| Change the system language | 1 | 1 | 2 | 2, no obvious place |
| Use a 24-hour clock | 2 | 2 | 2 | 2, no obvious place |
| Set the time zone | 2 | 2 | 2, no obvious place | 2, no obvious place |
| Stop an app's notifications | 1 | 1 | 1 | 1 |
| Do not disturb for an hour | 1 | 0 | 1 | 1 |
| Add a Google account | 1 | 1 | 1 | 1 |
| Choose what an account fills (mail, calendar) | 1 | 1 | 1 | 1 |
| Change my password | 1 | 1 | 1 | 1, wrong first (Your Account) |
| Change my name or picture | 1 | 1 | 1 | 1, wrong first (Your Account) |
| Add a family member | 2 | 2 | 1 | 1 |
| Ask for the password after sleep | 1, wrong first (Privacy) | 1, wrong first (Privacy) | 1 | 1 |
| Check for an update | 1, no obvious place | 0 | 1 | 2, no obvious place |
| Go back after a bad update | 1, no obvious place | 1 | 1 | 2, no obvious place |
| Join the beta | 1, no obvious place | 1 | 2 | 2, no obvious place |
| Set up a backup to a drive | 2 | 0 | 1, wrong first (Battery & Storage) | 2, no obvious place |
| Get back a deleted file | 2, no obvious place | 2 | 1 | 2, no obvious place |
| See which apps can use the camera | 1 | 1 | 1, wrong first (Apps & Agents) | 1 |
| Stop an app from starting at sign-in | 3 | 3 | 2 | 3, wrong first (Users & Groups) |
| Uninstall an app | 2 | 2 | 2 | 3, no obvious place |
| Let an app reach a folder | 2, wrong first (Privacy) | 2, wrong first (Privacy) | 2 | 3, wrong first (Privacy & Security) |
| Change the default browser | 2 | 2 | 1 | 2, no obvious place |
| Limit what agents can reach | 2 | 2 | 1 | 2 |
| See how much disk is left | 1 | 1 | 1 | 2, no obvious place |
| Find what drains the battery | 1 | 1 | 1 | 1 |
| See what drained my battery this afternoon | 1 | 1 | 1 | 1 |
| Is my battery worn out? | 2 | 2 | 1 | 1 |
| Turn the screen off sooner | 2, wrong first (Screen) | 2, wrong first (Screen) | 1 | 1, wrong first (Displays) |
| Why is the fan on? | 1 | 1 | 1 | 1 |
| Which version is this? | 2, no obvious place | 2 | 2 | 2, no obvious place |
| Turn on the screen reader | 1 | 1 | 1 | 1 |
| Reduce motion | 1 | 1 | 1 | 1 |
| Connect to a shared folder on a NAS | 2 | 2 | 2, no obvious place | 1 |
| Add a printer | 2 | 2 | 1 | 1 |
| Make the dock smaller | 2 | 2 | 2, no obvious place | 1 |
| Connect to a VPN | 3 | 3 | 2, no obvious place | 2 |
| Erase the computer to sell it | 2, wrong first (Storage) | 2, wrong first (Storage) | 2, wrong first (Battery & Storage) | 2, wrong first (Privacy & Security) |
| Save battery | 1 | 0 | 1 | 1 |
| **Steps in all (mean)** | **83 (1.46)** | **76 (1.33)** | **79 (1.39)** | **79 (1.39)** |
| **Within one step** | **33 of 57** | **34 of 57** | **35 of 57** | **38 of 57** |
| **Wrong first look** | **4** | **4** | **6** | **7** |
| **No obvious place** | **5** | **0** | **5** | **12** |

Nearly all of the steps past the first are the tabs. Since the round of 2026-12-29 the four things about updates and the version have no area whose name says them: "Maintenance" holds them.

The count goes by single words, and reports four first looks that are not right. "Accounts" is counted as found in "Your Account", for every organization alike.

- "Let an app reach a folder" goes to Privacy, which does have it by kind ("Files Outside Your Folder"). The count only accepts the app's own page.
- "Erase the computer to sell it" goes to Storage. The owner asked for one place. A person who looks in Storage finds nothing there about it; search finds it from "erase", "reset", "wipe" and "sell".
- "Get back a deleted file" finds none of its words in a name. All three reviewers went to Storage, where the backup is, without being sure.

**The caveat.** The look-words and the areas were written by the same agent, so the low counts are partly by construction. The review below is a second reading by others, but they are agents too: a hallway test with people who have not seen it is still wanted. Give them the 57 sentences and watch where they click first. The reference's steps are understated: our panes are flatter than macOS's, which put many of these behind tabs, sheets and "Options…" buttons.

### The groupings, reviewed

Three reviewers from three different makers of models, each in a fresh session and with none seeing another's answers (2026-12-23). None was told whose design it was.

**1. A blind sort.** Each was given the settings as 75 cards, with nothing of our areas, and asked to group and name them. Each made 16 groups. What they did with the pairs we had put together:

| Pair, in Ten rooms | Put together by |
| --- | --- |
| Wi-Fi with Bluetooth | none of three |
| Battery with storage | none |
| Updates with backup | none |
| Apps with privacy | none |
| Display with wallpaper | none |
| Keyboard with mouse | one |
| Sound with notifications | two |
| Apps with agents | two |

And what all three did that we had not: Wi-Fi with the rest of the network, Bluetooth with printers, storage with backup, erasing the computer with updates, encryption and saved passwords with privacy, and battery and power alone.

**2. A search for things.** Each was given only the sidebar and 66 things to find, and said where it would look first and how sure it was.

| Sidebar | First look right, of 66 | Not sure |
| --- | --- | --- |
| Fourteen areas, names only | 64, 64, 65 | 24, 21, 20 |
| Fourteen areas, with the second line | 64, 64, 64 | 14, 15, 13 |

The first or the second look was right for all 66. On the Ten rooms, with 58 things, the first look was right for 56, 56 and 57. So the old sidebar could be learned by its words; what was wrong was that its pairs did not belong together, which is what the owner saw.

**3. A critique** of the Ten rooms, by reviewers told that the groupings were in doubt. All three named the same four faults: Battery & Storage and Updates & Backup pair unlike things; starting over is buried in storage; Apps, Agents & Privacy holds too much; and inside Accessibility, Reduce Motion is under Moving when it is about seeing.

**What moved then** (iteration 6; the areas have shorter names since):

- Five rooms became nine areas: Wi-Fi & Network, Bluetooth & Printers, Screen, Desktop & Appearance, Apps & Agents, Privacy & Security, Battery & Power, Storage & Backup, Updates & About. The other five kept their names.
- Text Size went beside the display's size; turning the screen off went with sleep; encryption, the recovery key and saved passwords went to Privacy & Security; Reduce Motion went from Moving to Seeing, inside Accessibility; Start Over became a page of its own.
- Where two places are likely, the second has a row that leads to the first: Screen to sleep, Privacy & Security to the password, Accessibility to the text size, Storage & Backup to Start Over.

**What was not followed:**

- Two of three sorted the keyboard and the mouse apart. They stay together: no critique asked for the split, and one name covers both.
- Two of three gave About This Computer an area alone. It is one short page, and all three critiques would keep it beside Updates.
- Two of three sorted app updates with the apps. They stay with Updates, where two of three looked for them first.
- One sort made Sound and Notifications two areas, and Apps and Agents two. Both pairs stay.
- Two critiques would keep Screen & Look as one area, and two would keep Bluetooth beside Wi-Fi. All three blind sorts had put them apart.

**The second line.** The names alone were found as often as with a line under each, with less certainty. The sidebar has names only.

### Shorter names

The owner, 2026-12-26: "too many items have "X & Y", let's see if we can find title that encompass both for more clarity." Twelve of the fourteen areas had one. There are two ways out of a pair: a word that covers both, or two rows. The same 66 things were given to three reviewers from the same three makers, each in a fresh session, with two sidebars of names alone, the person's own row first.

| Sidebar | First look right, of 66 | Not sure |
| --- | --- | --- |
| Plain words, Sound and Notifications apart, Apps and Agents apart (chosen) | 62, 62, 62 | 27, 22, 19 |
| Broader words: Desktop, Input, Security, Power, System, Region; agents inside Apps | 61, 62, 60 | 30, 30, 24 |

- The first or the second look was right for all 66 in both.
- **A word that covers both** holds for Network, Devices, Appearance, Privacy, Battery and Storage. It does not for the keyboard with the mouse ("Input") or language with time ("Region"): people were less sure of both. So three names keep an "&": Keyboard & Mouse, Language & Time, and System & Updates, which is the owner's. "System" alone was found less surely for the version, the beta and starting over.
- **Two rows** for Sound and Notifications, Apps and Agents, and the person's own account apart from the others.
- Two misses were fixed after the test, and not asked again: updating apps moved to Apps, where all three looked, and Appearance has a row to the text's size. Counted with both, the same answers give 63, 64 and 64, about what the longer names gave.
- **What still misses**: "Why is the fan on?" goes to System & Updates with all three, and nothing there answers it (what used the battery does, in Battery). A place for what the computer is busy with is not in this design.

With sixteen rows the sidebar needs a window about 640 points tall; in a shorter one it scrolls, and an area opened from elsewhere is brought into view.

"Other Users", and the internet accounts under Your Account, came after this test and were not asked of the reviewers.

### Four ways to show an area's parts

The owner, 2026-12-27: "I'm not yet convinced that having the different sections on top of each other in the same page that scroll is the way to do. Propose other options side by side (maybe tabs)." The entry "Settings: tabs, and three other ways (compare)" draws the same areas four ways, each live. The counts are of the 57 things of the test. The owner's next answer refused none and asked for two tabs in Apps, so tabs stay.

| Way | One press away | Presses for all | For | Against |
| --- | --- | --- | --- | --- |
| **Tabs** (kept) | 33 | 83 | Short pages; one size of title; every part named and in sight; each part can end in a list | One more press for what is on another tab |
| **One page**, with bigger titles | 51 | 63 | Fewest presses | Nothing says what is below; two sizes of titles; Wi-Fi's networks come before other sections |
| **In the sidebar**, under the open area | 33 | 83 | One list to look in | The rows below move when an area opens; a second level in the sidebar |
| **Rows that go in** | 13 | 107 | The calmest first look; each row says how its part stands | One more press for everything; Back to change parts |

- The first tab is what most people open the area for, so the most common things stay one press away.
- A tab is not a step to come back from: Back leaves the area's page, never the tab.
- A tab does not repeat its area's name: Appearance opens on Theme, Storage on Disk, Battery on Usage.
- An area of one part has no tabs: Screen, Sound, Notifications, Privacy, Accessibility.
- Search goes to the right tab, and a result names it ("Storage › Backup").

### Agents' spending

The owner, 2026-12-29: "The "Work" page doesn't really make sense. Let's go back to the drawing board on that." The area then had two tabs; a third, Spending, was drawn on 2026-12-30 ("an agents spending/limits tab would be cool"). The owner, 2026-12-31: "I'm not sure the spending tab for agents makes sense. We could have a simple aggregate on the main agents page (including shared limit), and then more details on each agent when clicking on one. I'm trying to avoid duplicating the agents list in different tabs." So there is no Spending tab. Watching, stopping and reviewing agents stays in the Agents app.

### Tabs over a long page

The owner, 2026-12-31: "Let's go for progressive blur." The tabs are fixed over the top of the page, which scrolls under them; nothing is drawn behind them until something is under them, and then a blur that grows toward the top (in five steps, since the renderer has one radius for a blur and no mask). A blur that truly grows needs the renderer to take a radius that changes across an element. At the bottom the page fades where there is more to scroll, and not at its end. Every page opens at its top.

### Back and forward by a swipe

The owner, 2026-12-31: "Content should also support back gestures, using the overlay mode." A sideways stroke of two fingers over the page goes through the same history as the header's buttons, and does nothing where there is no page to go to. The page stays still and a round arrow comes in from the edge (look A of T973, its own files). A row that scrolls sideways under the fingers scrolls first. It is read as the arrow drawn over the page, not the page that slides away. The renderer part is T973's before its 4 point rule, which needs a renderer change that is not on our fork yet: a stroke is judged at its first movement.

### The Screen page

The owner, 2026-12-29: "let's go for a mix of A and C. But it will reconfigure based on the situation".

- **Several screens**: the arrangement, with the main screen under it; then a list of the screens, each gone into for its size, position, rotation, what it shows, brightness, refresh rate and color; then what all of them share.
- **One screen**: no arrangement and no main screen; its settings are on the page.
- A screen's place is said by a screen that it touches ("Right of 27-inch Monitor"): the main one where it touches it. The list and Position say the same.
- **The size** is five small pictures (fewer where it has fewer sizes), each the top left corner of a window with a few words, larger or smaller by the choice, cut by the picture's edge; upright where the screen is turned. They show no desktop, so that they are not taken for the theme's (owner, 2026-12-30).
- The arrangement and the list of screens show the wallpaper chosen in Appearance. Today that is a drawn stand-in, until there are photo files.

### The candidates

- **A. One subject an area** (the lead): a sidebar with the person's own account first, then fifteen more areas by name, in six groups; the page beside it runs the window's full height, as in Messages, with Back, the page's name and the search field on the line of the window's lights.
- **B. Home first**: the same areas, but the window opens on a home page that is also the search page: what is used every day, live (Wi-Fi, Bluetooth, volume, where sound goes, brightness, Do Not Disturb, power mode), then what needs a look (the update, the last backup), then the areas to go into, with Back. Fewest steps; one more step to move between areas.
- **C. By what you want to do**: areas named by the goal (Connect, See & Hear, Type & Point, Keep Safe, Apps & Agents...). Six wrong first looks: goals overlap (is the alert sound "See & Hear" or "Notifications"?).
- **Reference: as macOS does it**: macOS's organization filled with our settings, so the comparison is of organizations, not contents.

Where agents sit: A and B, in an area of their own; C, in "Apps & Agents"; the reference, linked from Privacy & Security. In every one, typing "agents" finds them first.

## 4. Search

Search is the first way in, not a last resort. The field is at the top of the window, at its right end (owner, 2026-12-29), and the results take the page's place. What follows is what the prototype does (T3206), shown by the canvas entries "Settings: search, try it", "…what pressing a result does" and "…the states"; the owner has not judged it yet.

**What is found**

- Every setting, by its name, by its other names (synonyms, other systems' names, the task in a person's words: "resolution", "dark mode", "uninstall") and by the name of the thing it is in.
- Every page: an area, and a part of one.
- Devices, printers and apps, by name.
- In the interface's language, in English, and in the other languages the person types in (a few German words stand for this). A result is shown in the interface's language.
- Every word typed must begin a word of it, in any order ("size text"). Case, accents, hyphens and apostrophes make no difference ("wifi").
- A typing error (one letter wrong, missing, added or swapped, in a word of four or more) is forgiven only when nothing answers what was typed as it is.
- Not found: what this computer does not have, and what sits inside one app's or network's own page (the app is found by its name).

**Order**: the exact name; then the start of words of the name; then other names (or the thing's); typing errors come alone. Within each, the order of the pages. Twelve results at most.

**A result shows** its area's tile, its name, where it lives ("Network › Wi-Fi"), and what it is set to now where that is a word (On, Balanced); a slider, a button and a panel of their own show nothing. Found by another name that its own does not explain, it says which ("Screen · “resolution”"). Two of one name in one place say their group too ("… › Plugged In"). A thing is listed once: a switch with its page's name (Wi-Fi) stands for the page.

**Pressing it**, two ways to be judged:

- A: the row goes to the setting on its page, which is brought into view, marked, and given the keyboard.
- B (the lean): a switch or a choice is changed right in the result; the rest of the row does as A. What is a switch or a choice is what a person most often searches for, and changing it where it is found saves a trip. A setting that cannot be changed here (not known, waiting on another, for administrators) has no control in its result.

**When the results go**: the field is emptied (Escape, its clear button, Back), which gives the page back as it was; a result is opened (Back then goes to the page from before the search: the search is not a step); an area is chosen in the sidebar.

**With the keyboard alone**: typing anywhere in the window, with nothing clicked, goes into the field. Up and Down move the mark from result to result, Return opens the marked one (the first, until the arrows move it), Tab reaches the results and their controls, Escape clears.

**Screen reader**: as the words change it hears how many results there are and the first ("7 results. Wi-Fi, Network."), then each one the arrows reach, with its place ("Known Networks, Network, 3 of 7"), and "Nothing found for …". After Return it is on the setting's control.

**Fast**: the results are in the frame of the key. Over the whole index (201 entries) a query takes 0.015 ms in the middle case and 0.16 ms at worst (a word that matches nothing, which is then tried for typing errors), measured in Node on an Apple M5; the index is built in a few milliseconds, once.

The real app's index needs from each pane, for every setting: a stable id, its title, its description, its other names (translated with the rest of the strings), the thing and group it belongs to, its control's kind (so a result can be live), and how deep it is. Panes register these at build time; nothing is scraped from the screen.

## 5. Icons

What the canvas entry "Settings: area icons (compare)" proposes:

- **A (the lead)**: a white solid glyph on a tile of the area's color, lit from above: the app icons' chosen direction (T224, direction C) made small, in its palette. Rounder and richer than line icons, which the owner found dated.
- **B**: the icon set's line glyphs in the text color, no tile (GNOME's way).
- **C**: line glyphs in the area's color, no tile.

The icon set (Lucide outlines, 93 with filled twins) lacked solid forms for 16 areas. An outside drawing model drew them from a prompt that named nothing of this project (Wi-Fi, Bluetooth, display, keyboard, trackpad, hand, drive, accessibility, backup, update, appearance, language, accounts, printer, agents, power); each SVG was read as untrusted text (only `svg` and `path` elements, no scripts, no references, no images). 13 are used (Wi-Fi is the shared set's own drawing since T676, with the weaker signals for the list of networks); they live in `glyphs.ts` for the round and would move into the icon set if A is chosen. Where neither a filled twin nor a drawn glyph exists (VPN, Dock), the line glyph is used on the tile; those want drawing too.

The sidebar is the library's, with each area's icon on its colored tile and a gap between the groups (added to the library for this; owner, 2026-12-31: "I still want the color icons like before, and the separations."). It has no second line.

## 6. The open choices

For the owner, with the lean:

1. **The organization**: One subject an area (lean), Home first, or By what you want to do. Lean: One subject an area, with B's "every day" group considered as the first screen when no area is chosen.
2. **The area icons**: A (lean), B or C.
3. **Where the photos come from**, and whether they ship in the image: with the owner.
4. **Where the notices go**: (a) a row of Maintenance's System tab, reached from the system's About window too (lean: one page, two ways in, and search finds it); or (b) only in the system's About window, outside Settings. Placed, not designed, until the owner picks.

Settled by the owner's answer of 2026-12-26: grouped rows on panels ("We should standardize that setting title + rows + extra text control"), controls at the regular size, titles in line with the rows' text, the person's account first. By the answer of 2026-12-27: rounder panels, long lists last, internet accounts with the person's own account and other users apart, starting over in one place. By the answer of 2026-12-28: tabs; no figures of one width but where numbers stand under each other; no line beside a pressed row.

Open, not for this round (the coordinators take it up once the organization is chosen):

- **Where settings are stored**: one file per area under the user's config folder, watched by the services that apply them (spec 04 §9.3), or one file for all (Q133). The touchpad pipeline's lean is a file the compositor watches (T271).

## 7. What the standard settings panel must hold (input to T279)

**In the library since T1589**, and used here for every group and row: `Section` (a title, a panel, a note), `SectionRow` (a label, a line under it, a picture, a value, a control at the end or under the label, the mark a search leaves, the chevron of a row that opens) and `SectionRows` (a component that returns several). Its title and note start in line with the rows' text, 12 points in (owner, 2026-12-26: "the titles might need to be left aligned with the text in the rows"). Its corners are 14 points, from 10 (owner, 2026-12-27: "The sections could maybe be a little more rounded."). A pressed row hides the lines beside it, and a value's figures are of one width only where asked (`isAlignedNumber`; owner, 2026-12-28).

What Settings still needs of it:

- **Tabs**: the prototype uses `SegmentedControl`, which looks right but is a choice to assistive technology, not tabs with their panels.
- **A part that is no row** (the charts, the storage bar) draws the panel's inset, the line above it and the mark by itself, and has to be told whether it is alone in its section.
- **A row that acts and opens nothing**: joining a network by pressing it. A row with a press has a chevron, and one without cannot be pressed.
- **The rows of a list as long as the person's own** (every app, the largest files, every network known): only the rows in view are drawn, while the group keeps its look, and its heading and note scroll with it. `<VirtualList>` can already hold such a row; what is missing is the group around it. (Found by T802.)
- **A state said aloud when it changes** (the update, the backup, the battery): a row's label is plain text to assistive technology.

Built locally in this prototype, plainly marked, and not added to the component library:

- **Status row** (`statusPanel.tsx`): a `SectionRow` with a large tile, the state in words, a line under it (in the danger color when something is wrong), and a bar or one action. For update, backup and battery.
- **Picture choices** (`modeChooser.tsx`, `wallpaperPreviews.tsx`, `wallpaperCollections.tsx`, `sizePictures.tsx`): pictures with or without names, the chosen one ringed in the accent, sharing the row's width or scrolling sideways past it.
- **Slider with stops** (`sizeSlider.tsx`): five marks, words at the two ends, no number. For the screen's size in B.
- **Arrangement of screens** (`screenStage.tsx`, `arrangement.ts`): pictures dragged with the library's `Draggable`. The rule for where one lands draws nothing, so the real page can use it as it is.
- **Swatches** (`accentChooser.tsx`): the accent's colors, the chosen one ringed.
- **Slider with words at its ends** (in `settingRow.tsx`): Quieter and Louder, Dimmer and Brighter. (Controls inventory: slider labels.)
- **Destructive button** (`dangerButton.tsx`): the danger color on a neutral button, apart at a pane's end, always asking in a dialog with large controls. (Controls inventory: destructive button, confirmation dialog.)
- **Storage bar** (`storageBar.tsx`): a segmented bar with its key, under a headline and a quieter figure at its end.
- **Bar chart** (`barChart.tsx`): bars from the start of a span to its end, in a few tones, a scale's words at the end, words under the bars, units that can be pressed to select. The framework has no chart component; it was built from views. Whether a small chart belongs in the library (bars, a level over time, selection, a key) is for T279 and the coordinator: Settings needs it for the battery and could use it for storage and network use; no other app needs one yet.
- **Showing a marked setting**: done with `native.reveal` and `native.focusFirst` around the row (`markedSpot.tsx`), since `SectionRow` takes no `ref`.
- **The search field** takes no `ref`, no focus from code and no `aria-activedescendant`: typing from anywhere fills it without moving the caret into it, and the marked result is said by a live region (`searchResults.tsx`).
- **A person's picture** (`personDisc.tsx`): their initials on a disc, in three sizes: the sidebar, a list, the top of their account.
- **Not needed in this round**: stepper and number field (no setting here wants a number typed; D208 rules it out for the display), disclosure group (a row that leads in did the work).
- **The window**: a settings window with a sidebar, search at its top and typing anywhere going into it; the same scene opened by Command-comma in an app for its own preferences (controls inventory: app-preferences window).
