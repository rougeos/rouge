# Status items: an inventory to choose from

Status: **decided in part** (2026-12-21): the owner chose option 2 of section 6, classic items with their own menus plus a Control Center (`decisions/D210-status-items-classic-plus-a-control-center.md`, a draft for the coordinator's review). The Control Center is designed with the notifications' column, `notifications.md` section 14. What follows is the inventory as written (task T193, first item; written 2026-12-18). The controls at the end of the menu bar and what each one opens: for each candidate, what macOS shows, what Windows 11 and GNOME do where they differ in a way worth knowing, what we would show (named with kit's components, and what is missing), and what it needs from the base system. A recommendation and a proposed question for the owner close it. No panel is built in this stage.

What binds this document, from decisions already made:

- **The layout (D80):** a global menu bar at the top, the focused app's menus at its start, the status items and the clock at its end; a dock at the bottom.
- **Behavior follows the classic macOS interface guidelines (D63)** unless we decide otherwise. For status items Apple's current guidelines say: "Display a menu — not a popover — when people click your menu bar extra. Unless the app functionality you want to expose is too complex for a menu, avoid presenting it in a popover"; and "Let people — not your app — decide whether to put your menu bar extra in the menu bar" (Human Interface Guidelines, "The menu bar", section "Menu bar extras", read 2026-12-18).
- **Predictability first** (the owner, spec 15: "It's all about predictability"). **Nothing changes on hover**, except a menu item's highlight and moving between open menus in the bar. **No entrance animations by default**: a menu or panel appears complete in its first frame.
- **The guarantees (D84 to D88, D173, spec 15 and spec 32):** the camera, the microphone, screen recording and location are always shown when in use, by the desktop, over a full-screen app too (D87, D173 answer 8); an app may run with no window only while it shows a status icon (D173 answer 5); nothing runs unseen, our own system apps excepted (D85); what starts at sign-in is asked for through a system dialog, default no (D173 answer 4); a message that something is in use names the app (D88).
- **The shell runs no app code** and takes what apps contribute (their status items and menus) as data (spec 15).

## 1. Rules that hold for every item (proposed)

1. **One click, one menu.** A press on an item opens its menu below it; a second press, Escape or a press outside closes it. While any menu of the bar is open, moving the pointer onto another title or item opens that one in its place, and Left and Right move between them, the app's menus and the status items alike, as on macOS. This is the library's `MenuBar` behavior, extended to the status items.
2. **A menu unless it cannot be.** Every item opens a menu built from `Menu` entries, on the menu's material (frosted, hairline, the menu shadow). Only the clock's panel (a month grid and notifications) is too much for a menu; it is a panel on the same material, opened and closed the same way.
3. **A fixed order, and positions that do not move.** The system's items keep their order. Items that come and go (indicators, app items) sit at the start side of the group, so the fixed items, counted from the screen's end, never shift when one appears.
4. **The user decides what sits in the bar,** in Settings (and by dragging with a modifier, later). An app cannot add an item the user has not allowed, except the status icon that D173 requires of an app running with no window, and the system's indicators, which nobody can remove.
5. **The system's indicators cannot be hidden, covered or pushed out.** When the bar runs out of room, app items are dropped first, then optional system items; the capture indicator, the background indicator and the clock never are.
6. **Keyboard reachable.** A key moves focus into the bar (macOS: Control-F2; ours to choose), then the arrows walk the items and Down or Return opens one. Every row of every panel is reachable with the arrows and Tab.
7. **Option shows more.** As on macOS, holding Option (our Alt) while opening an item may show more detail (the network's addresses, every audio device). That is a change by a key, not by hover, so it keeps the rule.
8. **No motion.** An item's icon changes state in one frame; nothing pulses or spins in the bar. Something that is happening (a scan, a connection) says so in words in the menu.
9. **Full screen.** When an app is full screen and the bar is hidden, the capture indicator stays visible on its own, in the screen's top corner at the bar's end (D87). The rest is reached by the pointer at the top edge, as on macOS, or after the action that always returns to the desktop (D84, Q99).

## 2. Kit's pieces: what exists and what is missing

Exported today from `kit/packages/components/src` (checked against `index.ts`, 2026-12-18): `Menu`, `MenuBar`, `ContextMenu`, `Select` (`menus.tsx`; a menu entry has a label, an icon, a shortcut, a checked mark, a disabled or destructive state and a submenu; separators and group headings), `Popover`, `Dialog`, `Tooltip` (`overlays.tsx`), `Slider`, `Switch`, `Checkbox`, `RadioGroup`, `SegmentedControl`, `Button`, `IconButton`, `Text`, `Link`, `Icon`, `TextInput`, `SearchField`, `List`, `Row`, `Column`. Icons come from `@rouge-kit/icons` (Lucide 1.92.0 with our twins).

What the panels below need and kit lacks:

| Id | Missing piece | Where it is listed | Used by |
| --- | --- | --- | --- |
| M1 | **Status item**: an icon, short text or both as a title of the bar's `MenuBar`, with its own states. The prototype's status row (`kit/apps/prototypes/desktop/desktop.tsx`) draws three static icons and the clock as text; they open nothing. `MenuBar` can already draw any title through its `title` render function, so this is small. | New. `inventory.md` row "Menu bar and app menu" still says not built, though `MenuBar` is (noted in T177's log). | Every item |
| M2 | **A control in a menu row**: a `Slider` or a `Switch` held in a menu entry, with the keys going to the control while its row is highlighted (macOS: a custom view in a menu item). `MenuEntry` has no such kind. | New | Sound, display, network and Bluetooth headers |
| M3 | **A rich menu row**: a second line of smaller text and trailing marks (signal strength, a lock, a battery level, "Connected"). `MenuEntry` has an icon, a label, a shortcut and a checked mark only. | New | Network, Bluetooth, sound devices, capture, background apps, agents |
| M4 | **A section that expands in a menu** ("Other Networks" with a disclosure), or the same as a submenu, which exists. | `inventory.md`: "Collapsible" (first set, not built) | Network |
| M5 | **A month grid**: today marked, arrows for the month. | `inventory.md`: "Date and time pickers" (later, not built); `kit/docs/proposals/controls-inventory.md`: "Date picker, graphical" | Clock |
| M6 | **Notifications**: the list in the clock's panel and the banner that appears at the screen's corner. | `inventory.md`: "Toast and notifications" (later, not built) | Clock, focus |
| M7 | **A level bar**: a thin bar filled to a share (battery charge; later the volume and brightness overlays). | `inventory.md`: "Progress bar and ring" (later, not built); controls inventory: "Gauge, linear capacity" | Battery, overlays |
| M8 | **A dot on a status item** (something needs you: an agent waiting, an update ready). | `inventory.md`: "Badge and status dot" (partly: a count in a list row) | Agents, updates |
| M9 | **A panel on the menu's material** that is not a menu, opened as a bar item. `Popover` today draws on the window's surface (`bg-surface-1`), not the frosted menu material; a variant is needed. | New (a variant of `Popover`) | Clock; any gathered panel |
| M10 | **Tiles** in the manner of Control Center: a square or wide button with an icon, a title, a state line, that toggles on press and opens its detail on a press of its chevron. | New; only if a gathered panel is chosen (section 4.20) | Gathered panel |
| M11 | **An accessibility glyph** for the accessibility item: the pinned icon set has none (`accessibility` is not an export; checked). | New drawing | Accessibility |

Icons named below are exports of `@rouge-kit/icons`, each checked by name: `wifi`, `wifiHigh`, `wifiLow`, `wifiZero`, `wifiOff`, `wifiLock`, `ethernetPort`, `network`, `plane`, `volume`, `volume1`, `volume2`, `volumeX`, `mic`, `micOff`, `battery`, `batteryFull`, `batteryMedium`, `batteryLow`, `batteryCharging`, `batteryExclamationPoint`, `plug`, `plugZap`, `bluetooth`, `bluetoothConnected`, `bluetoothOff`, `sun`, `sunDim`, `moon`, `keyboard`, `bell`, `bellOff`, `calendar`, `camera`, `video`, `screenShare`, `mapPin`, `navigation`, `bot`, `download`, `refreshCw`, `hardDrive`, `userRound`, `power`, `lock`, `appWindow`, `layers`, `circleDot`, `squareStop`, `clock`.

## 3. Notation

Each item below gives: **macOS** (classic, that is before 2020, and current: macOS 26 and later as Apple's pages describe it; the project's macOS test machine, on macOS 27, was not opened for this); **Windows 11 and GNOME**, only where they differ usefully; **ours**: the icon's states, then the menu row by row, each row with the component it is made of; **base system**: what the item reads and commands, for the OS coordinator. "In the image" means `os/elements/rouge/system.bst` on `main` as of 2026-12-18; "in freedesktop-sdk" means an element of the pinned freedesktop-sdk 26.08.6 that our image does not include yet.

## 4. The items

### 4.1 Network (Wi-Fi, wired, VPN)

**macOS.** Classic: a Wi-Fi menu extra, its fan of arcs showing the signal; the menu listed "Wi-Fi: On", "Turn Wi-Fi Off", the networks with a lock and signal for each and a check on the joined one, "Join Other Network…", "Create Network…", "Open Network Preferences…". Option-click showed the joined network's details (address, router, channel, signal and noise). A separate VPN extra showed a VPN's state and its Connect and Disconnect commands. Wired had no item. Current: the Wi-Fi item is in Control Center and, by default, in the bar; the menu has a "Wi-Fi" header with a switch, "Known Network" and "Other Networks" sections (the second folds behind a disclosure), personal hotspots of nearby phones, and "Wi-Fi Settings…". VPNs appear as their own control.

**Windows 11 and GNOME.** Neither gives network its own menu: one button for network, sound and battery opens Quick Settings, where Wi-Fi is a tile whose arrow opens the list in the same panel. GNOME's tiles show wired, Wi-Fi and VPN as separate toggles with menus, and airplane mode as a tile. Both handle a network that needs a sign-in page (a captive portal) by opening a browser window by themselves; macOS does the same.

**Ours.**

Icon states (one item covers every network): Wi-Fi joined at three strengths, `wifiLow`, `wifiHigh`, `wifi`; Wi-Fi on and not joined, `wifiZero` drawn at the secondary ink; Wi-Fi off, `wifiOff`; wired and connected with Wi-Fi not in use, `ethernetPort` (or `network`); a VPN up, the same icon with a small lock (`wifiLock` for Wi-Fi; a lock badge on the wired glyph, a small drawing of ours); no connection at all, the Wi-Fi glyph with an exclamation mark (a drawing of ours); airplane mode, `plane`. A network that needs a sign-in shows the joined icon with the exclamation mark until signed in.

Menu, row by row:

| Row | Made of |
| --- | --- |
| "Wi-Fi" with a switch at its end | M2 (a `Switch` in a menu row) |
| The joined network: its name, a lock if secured, its signal; checked | M3, checked mark (`MenuEntry.checked`) |
| Heading "Known Networks", then each known network in range, with lock and signal | group heading (exists), M3 |
| "Other Networks", folded; open, every other network in range, strongest first; "Scanning…" as text while the list fills | M4 (or a submenu, which exists), M3 |
| "Join Other Network…" (opens a dialog: name, security, password) | menu item; `Dialog`, `TextInput`, `Select` |
| Separator | exists |
| Wired, when a cable is in: "Ethernet", a second line "Connected, 1 Gb/s" or "Cable unplugged"; no action | M3 (disabled-looking info row) |
| Heading "VPN", then each VPN profile with a switch | group heading, M2 |
| "Sign In to Network…", only while a sign-in page is required | menu item |
| Separator, "Network Settings…" | exists |

With Option held: under the joined network, its addresses, router, channel and signal as plain rows (M3). Joining a secured network asks for its password in the system's dialog (`Dialog` with `TextInput`), never in the menu itself.

**Base system.**

- A network daemon with a D-Bus interface the shell can read and command: devices, their states, access points with signal and security, scan requests, connect and disconnect, the radio on and off, VPN profiles up and down, the connectivity check that detects a sign-in page. **The image today has systemd-networkd and wpa_supplicant, not NetworkManager** (checked `system.bst`: `vm/config/networkd.bst`, `components/wpa-supplicant.bst`), while spec 04 section 3.3 designs shared Wi-Fi profiles (D35) and per-user VPNs on NetworkManager. NetworkManager and ModemManager are elements of freedesktop-sdk. Choosing and adding the daemon is the OS coordinator's.
- A **secret agent**: the shell must answer the daemon's password requests with the system's dialog (NetworkManager's `SecretAgent` interface, if that is the daemon).
- Which VPN kinds are built in (WireGuard is in NetworkManager itself; OpenVPN and others are plugins, none in freedesktop-sdk by name: not checked further).
- The radio switch for airplane mode (rfkill), shared with Bluetooth.

### 4.2 Sound (output, input)

**macOS.** Classic: a speaker whose waves follow the volume; the menu held a vertical slider (later horizontal), and Option-click listed output and input devices with a check on each one in use. Current: the Sound item (in Control Center; in the bar by default "when active" or always, as the user chooses) shows a volume slider, the output devices with a check (AirPlay speakers among them), and "Sound Settings…". The input device is chosen in Settings only. Volume keys show an overlay (task T193's second item).

**Windows 11 and GNOME.** Volume is a slider in the gathered panel, with an arrow that opens the output list; Windows adds per-app volume in the same place. GNOME puts a microphone slider under the output slider while the microphone is in use.

**Ours.**

Icon states: muted, `volumeX`; volume zero, `volume`; low, `volume1`; high, `volume2` (the boundary at a third, as macOS draws it: our choice to judge).

| Row | Made of |
| --- | --- |
| "Sound" heading | group heading |
| Output volume slider, muted when dragged to zero; the mute key mutes without moving the knob | M2 (`Slider` in a row) |
| Heading "Output", then each output device (built-in speakers, headphones, HDMI display, Bluetooth headset) with a check on the one in use | group heading, checked items; M3 for a second line (a Bluetooth device's battery) |
| Heading "Input", then each input device with a check, and an input level slider under it | group heading, checked items, M2 |
| Separator, "Sound Settings…" | exists |

Proposed: the input section shown always, not only with Option, since an unknown microphone is a common question; per-app volume left to Settings, to keep the menu short. Both are choices to judge.

**Base system.**

- PipeWire 1.6.11 with WirePlumber 0.5.19 and pipewire-pulse, **in the image** (spec 32 section 0): read nodes and the default sink and source, set volume and mute per node, set the default device (WirePlumber's default-nodes metadata), be told of changes.
- Bluetooth audio needs BlueZ (section 4.4).
- The volume and mute keys handled by the compositor, which shows the overlay.

### 4.3 Battery and power mode

**macOS.** Classic: a battery glyph with optional percentage; the menu showed the time remaining or "Calculating…", "Power Source: Battery" or "Power Adapter", "Show Percentage", "Open Energy Saver Preferences…"; Option-click showed the battery's condition. Current: the battery item (in the bar by default on laptops) shows the percentage at the top of the menu, the power source, "Using Significant Energy" with the apps that are, and "Battery Settings…"; Low Power Mode is in Settings (and, in recent versions, a control that can be added: not checked at a given version). On a desktop Mac there is no item.

**Windows 11 and GNOME.** Windows shows the battery in the gathered button, with a power-mode choice (best power efficiency, balanced, best performance) and an energy saver toggle. GNOME shows the percentage in its gathered panel's header and a "Power Mode" tile with three modes (performance, balanced, power saver), served by power-profiles-daemon.

**Ours.**

Icon states: by charge, `batteryFull`, `batteryMedium`, `batteryLow`, and `batteryExclamationPoint` under 10%, the last in the danger color; charging, `batteryCharging`; on power and full, `plugZap` or the full glyph with a plug (to judge). Optional percentage beside it as text, off by default as on macOS (Settings). The item exists only on a machine with a battery.

| Row | Made of |
| --- | --- |
| "Battery" heading with "82%" at its end, and a level bar under it | group heading, M3, M7 |
| "Power Source: Battery" (or "Power Adapter"); "About 5 h 10 min left" (or "Fully charged", "2 h until full", "Calculating…") | M3, disabled info rows |
| Heading "Power Mode", then three checked items: "Low Power", "Automatic", "High Performance" (names to choose) | group heading, checked items |
| Heading "Using Significant Energy", then each app with its icon; "No apps using significant energy" otherwise | group heading, M3 |
| Separator, "Battery Settings…" | exists |

Whether a power mode exists at all, and what each mode does, is the OS coordinator's to design under D119 (sleep and power are paramount, and win over speed) and D132 (performance). The menu shows it only if it exists.

**Base system.**

- UPower, **in the image**: charge, state, time estimates, power source, battery health; change signals.
- A power-mode service, **in neither the image nor freedesktop-sdk** (no power-profiles-daemon or tuned element; checked the element list). Either ours or added as an element; the policy behind each mode is the open part.
- Per-app energy: no service gives it today. Proposed: the system's own reckoning from each app's scope (processor time from its cgroup, GPU time from the driver's per-client counters), using the app scopes of spec 32 section 1; ASSUMED to be enough for a ranking, to measure.

### 4.4 Bluetooth

**macOS.** Classic and current alike: a Bluetooth glyph (outlined when off, a dimmed one with no device connected, solid with a connection); the menu has "Bluetooth" with a switch, the paired devices with their connection state and, for headsets, keyboards and mice, their battery level; a press connects or disconnects; "Bluetooth Settings…". Pairing a new device is in Settings. Current macOS keeps it in Control Center, not in the bar by default.

**Windows 11 and GNOME.** A tile in the gathered panel; GNOME's opens a list of paired devices to connect.

**Ours.**

Icon states: off, `bluetoothOff`; on with nothing connected, `bluetooth`; something connected, `bluetoothConnected`. The item exists only when the machine has a Bluetooth adapter.

| Row | Made of |
| --- | --- |
| "Bluetooth" with a switch | M2 |
| Heading "Devices", then each paired device: its kind's icon, its name, a second line "Connected" or nothing, its battery level at the end; a press connects or disconnects | group heading, M3 |
| Separator, "Bluetooth Settings…" (pairing happens there) | exists |

**Base system.**

- BlueZ: **in freedesktop-sdk, not in the image** (`components/bluez.bst`). Spec 04 section 3.3 already plans one bluetoothd with its state in the shared area (D35). The shell reads adapters, devices, connection state and battery levels, and commands power, connect and disconnect.
- A pairing agent: the shell answers BlueZ's pairing requests (confirm a code, type a PIN) with the system's dialog.
- PipeWire's BlueZ plugin for audio (in the image already, spec 32 section 4.1).
- rfkill for the radio, shared with airplane mode.

### 4.5 Display: brightness and night light

**macOS.** Classic: a Displays extra for resolution and mirroring; brightness had keys and Settings only. Current: Control Center's Display module holds a brightness slider; its detail adds Dark Mode, Night Shift and True Tone switches, the displays to mirror or extend to, and "Displays Settings…". Not in the bar by default. Brightness keys show an overlay.

**Windows 11 and GNOME.** A brightness slider in the gathered panel, and a night light tile (Windows: "Night light"; GNOME: "Night Light", with a dark style tile next to it).

**Ours.**

Icon states: `sun` (brightness); with night light on, `moon` (to judge whether the item reflects it). Off in the bar by default; the brightness keys and the overlay are the usual way.

| Row | Made of |
| --- | --- |
| "Display" heading; a brightness slider per display that can be dimmed (the built-in one first, then external displays that answer) | group heading, M2 |
| "Night Light" with a switch; second line "Until 7:00 AM" or "Off until 9:00 PM" | M2, M3 |
| "Dark Appearance" with a switch | M2 |
| "Adjust Automatically" (ambient light) with a switch, only where a light sensor exists | M2 |
| Separator, "Displays Settings…" | exists |

**Base system.**

- The built-in panel's backlight: through logind's `SetBrightness` on the session (systemd's interface for an unprivileged session to set a backlight; ASSUMED present in systemd 261.5, not checked), and the backlight devices under `/sys/class/backlight` to read.
- External displays over DDC/CI: no element in freedesktop-sdk (no ddcutil; checked the list). Either an element of ours or left out at first.
- The ambient light sensor: iio-sensor-proxy, **in the image**.
- Night light is the compositor's own (a color transform at scan-out), not a base service. Its sunset schedule needs the time zone at least, or location through geoclue (section 4.8), which is not in the image.

### 4.6 Keyboard input source

**macOS.** Classic and current: the Input menu (it is the very picture in Apple's guidelines for menu bar extras) appears by itself once a user has more than one input source; it shows the current source as a flag or letters; the menu lists the sources with a check, "Show Emoji & Symbols", "Show Keyboard Viewer", "Open Keyboard Settings…". Control-Space switches.

**Windows 11 and GNOME.** The same idea, as letters ("ENG", "en"); Windows puts it in the taskbar next to the clock.

**Ours.**

Icon states: the current source as two or three letters ("US", "FR", "あ"), as text in the bar's ink; never a flag (a language is not a country). Shown only while the user has two or more sources.

| Row | Made of |
| --- | --- |
| Each source with a check on the current one, its switching shortcut beside the first | checked items, `Shortcut` |
| Separator, "Show Emoji & Symbols" (the system's emoji picker, D147) | menu item |
| "Start Dictation" (D146), when dictation exists | menu item |
| Separator, "Keyboard Settings…" | exists |

**Base system.**

- Keyboard layouts are the compositor's (xkbcommon and xkeyboard-config, the latter in freedesktop-sdk).
- Input methods for Chinese, Japanese, Korean and the like need an input-method daemon: **neither fcitx5 nor IBus's daemon is in freedesktop-sdk or the image** (only client pieces: `fcitx5-gtk`, `libibus`; spec 02 section 11 says the same). A choice and an element for the OS coordinator, and the compositor's input-method protocol for kit.

### 4.7 The clock, the calendar, notifications and Do Not Disturb

**macOS.** Classic: the clock's menu showed the full date, "View as Analog/Digital" and "Open Date & Time Preferences…"; Notification Center was a separate icon at the bar's far end, opening a side panel of notifications and a "Do Not Disturb" switch. Current: a press on the date and time opens Notification Center (notifications and widgets, a calendar among them); Focus (Do Not Disturb and named modes, each with a duration: "For 1 hour", "Until this evening") is a Control Center module, and the bar shows a Focus glyph while one is on.

**Windows 11 and GNOME.** Windows: the clock opens a panel of notifications above a month calendar, with a "Do not disturb" bell and a focus timer. GNOME: the clock sits in the bar's center and opens notifications beside a month grid with the day's events, and a "Do Not Disturb" switch under the notifications. Both put notifications and the calendar together under the clock.

**Ours.** The clock is text: the day, the date and the time ("Fri Dec 18 10:42"), its format in Settings. While Do Not Disturb is on, `bellOff` (or `moon`) sits just before the clock. With unread notifications, no badge: macOS shows none, and a count that changes in the bar is the kind of motion we avoid (to judge).

The clock's panel, the one panel that is not a menu (M9):

| Row | Made of |
| --- | --- |
| The full date ("Friday, December 18, 2026") | `Text` |
| A month grid, today marked; arrows for the month, a press on a day shows its events | M5, `IconButton` |
| The day's events from the Calendar app (D92): time, title, calendar's color; "No events" otherwise; a press opens the event in Calendar | M3 rows in a `List` |
| "Do Not Disturb" with a switch; a submenu or menu of durations: "For 1 Hour", "Until Tonight", "Until Tomorrow" | `Switch`, `Menu` |
| Notifications, newest first, grouped by app; each with app icon, title, body, time; a press opens it; "Clear" per group | M6 |
| "Notification Settings…", "Date & Time Settings…" | `Link` or `Button` |

Proposed: named Focus modes (Work, Sleep) are later; Do Not Disturb alone first. Whether the panel holds notifications at all, or only the calendar with notifications in a second item, is in the question (section 6).

**Base system.**

- Time, time zone and its automatic setting: systemd's timedated and timesyncd (in systemd, in the image; that timesyncd is enabled: not checked). Automatic time zone needs location (geoclue).
- The calendar's events come from the Calendar app's data through an interface of ours (D92, spec 17), not from the base system.
- Notifications: the shell is the notification server (the freedesktop notifications interface on the session bus) and the backend of the portal's notification interface (spec 03 lists our portal backends). Nothing new in the base system, but their settings live in `~/config` (spec 04 section 7 already deletes an app's notification entries with the app).

### 4.8 Camera, microphone, screen recording and location in use

**macOS.** Current only (since 2020): a dot beside Control Center in the bar, orange for the microphone, green for a camera (which wins when both are in use), purple for system audio being recorded, and an arrow for location; only one shows at a time (Apple's Mac User Guide, Control Center page, read 2026-12-18). Control Center then shows, at its top, which apps are using them. Screen recording shows a separate stop button in the bar while it lasts. The dot cannot be hidden.

**Windows 11 and GNOME.** Windows shows a microphone, camera or location icon in the taskbar's tray; hovering names the apps. GNOME shows camera, microphone, screen sharing and location icons at the bar's end; screen sharing's has a "Stop" button.

**Ours.** One system item, always in the same place, the first of the system's group (section 5), present only while something is in use, which no app can hide (D87, D173 answer 8).

Icon states: one glyph per kind in use, side by side and not merged into one dot (we name what is used, which macOS's single dot does not): `mic` in orange, `video` (or `camera`) in green, `screenShare` in purple, `navigation` for location. The colors are macOS's convention; a choice to judge. When the bar is hidden in full screen, the same glyphs stay drawn in the screen's corner (rule 9).

| Row | Made of |
| --- | --- |
| For each use: the app's icon and name, the kind ("Microphone", "Camera", "Screen", "Location"), since when ("for 12 minutes"); a press brings the app forward | M3 |
| For a screen recording or sharing: "Stop" at the row's end | M3 with a `Button` |
| What cannot be attributed to an app: a plain name (D173 answer 7: "another person on this computer", "the printing service") | M3 |
| Separator, "Privacy Settings…" | exists |

The screenshot tool's own recording (D161) adds the stop button macOS has, `squareStop`, as its own item while it records; that item is ours and needs no permission.

**Base system.** Designed in spec 32 section 4, not built: the capture monitor (the PipeWire graph and the device watch), publishing `{subject, kind, since}` on the user bus; screen capture known to the compositor itself; location through geoclue, **in freedesktop-sdk, not in the image** (only its library is in the image, spec 32 section 4.4). The shell reads the monitor only (task T110).

### 4.9 Apps running in the background

**macOS.** No single item. An app with no window may keep its own menu bar extra; macOS tells the user once, by a notification, that "Background Items" were added, and lists them in Settings (General, Login Items). An app with no extra and no window runs unseen.

**Windows 11 and GNOME.** Windows puts apps' tray icons behind a chevron of hidden icons, so a background app can be out of sight. GNOME 44 added a "Background Apps" section at the bottom of its gathered panel, listing Flatpak apps with no window, each with a button to quit; a report against GNOME 50 says the section is gone (a bug report of April 2026, not checked).

**Ours.** D85 and D173 answer 5 require it: an app with no window runs only while it shows a status icon. Whose icon that is, the app's own item or the system's indicator, is open (Q200). Two ways, which can be combined:

- **The app's own item** (an app-contributed item, section 4.19). Familiar on every system; the app chooses its icon and menu, and the shell adds, always, a last section of its own to that menu: the app's name, "Running in the background", "Quit".
- **One system item** that lists every app with no window: `layers` (or `appWindow`) with the count beside it; present only while there is at least one.

| Row | Made of |
| --- | --- |
| "Running in the Background" heading | group heading |
| Each app: icon, name, second line "Since 9:14 AM" or "Started at sign-in"; at its end "Quit" | M3 with a `Button` |
| Separator, "Login Items Settings…" (what starts at sign-in, D173 answer 4) | exists |

Proposed: both. An app's own item is how the app is useful from the bar; the system item is the one place where the user always finds the full list and can quit any of them, which is what D85 promises. Our own system apps are exempt and listed in neither (D85).

**Base system.** Spec 32 section 3.1 designs the session service that joins processes (the user manager's app scopes), environments, windows (the compositor's table) and registered status icons, ends an app with neither a window nor an icon after a grace period, and publishes the list the shell draws. Section 3.2 designs the sign-in list. The status icons registry (a status notifier watcher, run by the shell) is in the same design.

### 4.10 Agents

**macOS, Windows, GNOME.** No equivalent: agent apps add their own menu bar extras.

**Ours.** The OS has a first-class agent manager (pillar 7), agents run in environments (spec 05), envd lists them, and spec 32 section 3.1 says environments are shown "under the agent manager", not in the background list. An agent at work is also the case where the user most needs to see, at a glance, that something is running and whether it is waiting for them (spec 05: approvals surface as notifications).

Icon states: no agent running: no item (or the user's choice to keep it); one or more running, `bot` with the count; an agent waiting for the user (an approval, a question), the same with a dot (M8); an agent stopped on an error, the dot in the danger color. No spinning or pulsing.

| Row | Made of |
| --- | --- |
| Each agent: its name, its task in one line, its state ("Working, 14 min", "Waiting for you", "Stopped: error"); a press opens it in the agent manager | M3 |
| For a waiting agent, under its row: "Review…" | menu item |
| Development environments that are running, in a second section, the same way | group heading, M3 |
| Separator, "Pause All Agents", "Open Agent Manager" | menu items |

Proposed: this item is the agent manager's, a system app, and appears in the system's group. Agent work is parked (spec 05, D38), so this item is for later, but its place in the order is worth fixing now.

**Base system.** envd's list of environments and their states, and the agent manager's states and approvals (spec 05 section 5); the dot for "waiting" comes from the agent manager, not from the base system.

### 4.11 Lock, sleep, restart, shut down, sign out: the account and power commands

**macOS.** Classic and current: not a status item. They are in the Apple menu at the bar's start: "About This Mac", "System Settings…", "App Store…", "Recent Items", "Force Quit…", "Sleep", "Restart…", "Shut Down…", "Lock Screen", "Log Out *name*…". The menu is the same in every app.

**Windows 11 and GNOME.** Windows: the power button and the account in the Start menu. GNOME: the gathered panel's top row holds screenshot, settings, lock and a power button that opens suspend, restart, power off and log out.

**Ours.** D80 put the focused app's name and menus at the bar's start; nothing there yet plays the Apple menu's part. Two ways:

- **A system menu at the bar's start**, before the app's name, as the Apple menu: a glyph of ours (the project's mark) opening "About This Computer", "Settings…", "Force Quit…" (where the "in use" and "not responding" cases meet D86 and D88), "Sleep", "Restart…" (or "Restart to Update…", section 4.14), "Shut Down…", "Lock Screen", "Sign Out *name*…". Always present, the same in every app, predictable.
- **An account item at the bar's end**, as GNOME's power menu or macOS's fast user switching, with the same commands.

Proposed: the system menu at the start, as classic macOS, with every row a plain `Menu` entry (with `Shortcut`s: lock and force quit have well-known ones). It changes D80's layout at the bar's start, so it is the owner's.

**Base system.** logind (in the image): suspend, reboot, power off, lock and terminate the session, and their inhibitors (an app that must not be interrupted, D170, shows its name in the confirmation dialog, D88); the account service (spec 26) for the user's name and picture. Restart and shut down that wait for apps to save are the session's.

### 4.12 Switching between people (fast user switching)

**macOS.** An optional item showing the user's name, full name or a glyph; the menu lists the other accounts (a press switches to theirs), "Login Window…", "Users & Groups Settings…".

**Ours.** Multi-user is decided (D22). Shown only while the machine has two or more accounts and the user has asked for it (off by default, as macOS). `userRound`, or the user's first name as text.

| Row | Made of |
| --- | --- |
| The current user: picture, name, "Signed in" | M3 |
| Each other account, with "Signed in" if they are; a press switches | M3 |
| Separator, "Sign-In Screen…", "Users Settings…" | exists |

**Base system.** The account service (spec 26) and logind's sessions and seat switching.

### 4.13 Accessibility shortcuts

**macOS.** An optional Control Center module (and bar item) with switches for the features the user picks: VoiceOver, Zoom, Increase Contrast, Reduce Motion, Reduce Transparency, and others. GNOME shows an accessibility menu in the bar when "Always Show Accessibility Menu" is on.

**Ours.** For later, off by default: a list of switches (M2) for the features that exist then: screen reader, zoom, increase contrast, reduce motion (the portal's setting already carries it, spec 03), reduce transparency, sticky keys; "Accessibility Settings…". Glyph: missing (M11). Base system: none beyond the screen reader's own service, which does not exist yet.

### 4.14 Updates and storage

**macOS.** No item. Updates show a badge on System Settings and a notification; "Restart to update" comes as a notification. Storage: a notification when the disk is nearly full.

**Windows 11 and GNOME.** Windows shows an update glyph in the tray while a restart is needed, and changes "Restart" to "Update and restart" in the power menu; GNOME offers "Restart & Install Updates" in its power menu.

**Ours.** The OS updates as one image, staged in the background and applied at the next start (bootc, D18). Proposed: **no permanent item.** While an update is staged, the system menu's "Restart…" reads "Restart to Update…" and one notification says so; no dot in the bar by default (it would be a change the user did not cause; to judge). Storage: no item; a notification when a user's folder or the disk runs short (spec 31). A status item for either is not worth its room.

**Base system.** bootc's staged state (the image staged and its version), fwupd for firmware updates (in the image), the free space of each folder (spec 31).

### 4.15 Backup

**macOS.** Time Machine's optional item: a clock arrow that turns during a backup; the menu shows "Latest Backup: Today, 10:12", "Back Up Now", "Browse Time Machine Backups", "Open Time Machine Settings…".

**Ours.** Off-machine backup is a launch feature (vision; D100, D116). Proposed: an optional item, off by default, `refreshCw` or a drawing of ours (it would not turn: rule 8; "Backing up… 42%" in the menu instead). Rows: latest backup (M3), "Back Up Now", "Browse Backups…", "Backup Settings…". Base system: the backup service of spec 20 and its state.

### 4.16 Now playing

**macOS.** A Now Playing module in Control Center (and in the bar when something plays, optionally): artwork, title, artist, play and pause, next. Windows and GNOME show the same with the notifications.

**Ours.** Later. If wanted: in the clock's panel, above the notifications, or as an optional item. Base system: none; apps publish it on the session bus (the MPRIS interface), read by the shell.

### 4.17 Search (the quick launcher)

**macOS.** A magnifier opening Spotlight, by default in the bar. **Ours:** depends on the launcher's form (D174, Q168, not decided). If it is a panel like Spotlight, an optional item that opens it; its key is the usual way.

### 4.18 Screen mirroring and casting

**macOS.** A Screen Mirroring module: the displays and AirPlay receivers nearby. **Ours:** later; wired displays are in Settings and in the display item. Wireless casting needs a protocol and a service that do not exist in the image.

### 4.19 Items that apps contribute

**macOS.** Any app may add a menu bar extra (`NSStatusItem`, `MenuBarExtra`); since macOS 26 the user decides in Settings which may show. Apple's guidance: a menu, not a popover; let the user decide; do not rely on being shown.

**Ours.** An app contributes an item as data: an icon (from our set or the app's, drawn by the shell in the bar's ink: template icons only, no color, as macOS does by default), a label for accessibility, and a menu described as entries the shell draws with `Menu` (the same entries as an app's menus in the bar, D151's protocol). The shell runs no app code (spec 15). They sit at the start side of the group, in the order the user arranged them, and are the first dropped when room runs out. A popover drawn by the app itself is not offered at first.

**Base system.** A status-icon registry on the session bus, run by the shell (spec 32 section 3.1 proposes the status notifier watcher, with the item's owner named by its bus connection, never by what the app says), and the menu as data over the bus.

### 4.20 One gathered panel against one menu per item

**macOS.** Classic: one menu per item, nothing gathered. Since 2020: Control Center, a panel of tiles (Wi-Fi, Bluetooth, AirDrop, Focus, Screen Mirroring, Display, Sound, Now Playing, and optional ones) behind one glyph, each tile toggling on a press and opening its detail on a press of its arrow; the user copies any tile to the bar as its own item. In macOS 26 the user arranges Control Center and the bar, and apps may add controls to both (Apple's Mac User Guide, read 2026-12-18; reviews of macOS 26 note that the two places to configure the same items confuse).

**Windows 11 and GNOME.** Gathered only: one button for network, sound and battery opens one panel with tiles and sliders (and in GNOME the power commands); the clock opens notifications and the calendar.

What each costs us:

| | One menu per item (classic) | A gathered panel (Control Center) |
| --- | --- | --- |
| Guidelines (D63) | As the guidelines say: a menu, not a popover | A popover of tiles, the case the guidelines advise against |
| Predictability | Each control always in the same place; one press to it | Two presses for most controls; tiles move when the set changes |
| Room in the bar | 4 to 6 fixed items plus the clock | 2 or 3 |
| Kit's pieces | M1, M2, M3, M4, M7: small additions to `Menu` | All of those, plus M9 and M10 (tiles), a new kind of surface |
| Keyboard | Arrows through rows, as every menu | A grid of tiles, then a detail view: more to design |
| Later | A gathered panel can be added as an optional item, made of the same rows | Separate items can be offered as copies, as macOS does |

## 5. Recommendation

**One menu per item, in the classic manner; no gathered panel for now; a system menu at the bar's start for the account and power commands.** Reasons: it is what the classic guidelines say for status items (a menu, not a popover), it keeps every control one press away in a place that never moves, it needs only small additions to the `Menu` the library already has, and a gathered panel can be added later out of the same rows if the bar fills up.

The bar's end, from the start side of the group to the screen's edge:

```
[app items…] [capture] [background apps] [agents]  [input source] [Bluetooth] [sound] [network] [battery]  [clock]
 come and go  ——— system indicators: only while active ———   ———— fixed, in this order, by default ————
```

- **In the bar by default:** network, sound, battery (machines with a battery), the clock. Bluetooth where there is an adapter (macOS has it in Control Center only; with no Control Center it needs its own place). The input source when the user has two or more.
- **System indicators, shown only while they apply, never removable:** camera, microphone, screen and location in use; apps in the background; agents (when agent work exists).
- **Available, off by default (Settings):** display (brightness, night light), Do Not Disturb's own glyph beyond the one shown while it is on, switching between people, accessibility, backup, search.
- **Under the clock:** the calendar, the day's events, notifications and Do Not Disturb, as macOS, Windows and GNOME all gather them.
- **In the system menu at the start:** about, settings, force quit, sleep, restart (to update), shut down, lock, sign out.
- **For later:** agents (with agent work, D38), accessibility (with its features), now playing, backup (with D100's service), screen mirroring, named focus modes, a gathered panel, per-app volume.

What to build first, when the owner has chosen: M1, M2 and M3 (they make network, sound, battery, Bluetooth and the input source possible), then M9 with M5 and M6 for the clock. Each with made-up state in the canvas prototype of the menu bar (task T193's second item).

## 6. The proposed question for the owner

To be asked by the kit coordinator, not by this document's author.

> The menu bar's status items: how should they work? The inventory is kit/design/status-items.md (20 candidates, each with what macOS, Windows and GNOME show and what we would show). In every option the camera, microphone, screen and location indicator, the background-apps indicator and the clock are always there, and nothing changes on hover.
>
> 1. **Classic Mac (recommended):** each item opens its own menu. By default: network, sound, battery, Bluetooth, the clock; the input source when you have two. The clock opens the calendar, notifications and Do Not Disturb. Brightness, accessibility and the like are items you add in Settings. Lock, sleep, restart and shut down go in a system menu at the bar's start, like the Apple menu.
> 2. **Classic plus a Control Center:** the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.
> 3. **One gathered panel, as Windows 11 and GNOME:** network, sound and battery are one button that opens a panel of toggles and sliders, with the power commands in it. The clock opens the calendar and notifications.
> 4. **Build 1 and 2 in the canvas first** with made-up state, and choose by looking.

## 7. For the OS coordinator: what the panels need from the base system

| Item | Service it reads and commands | In the image today? |
| --- | --- | --- |
| Network | A network daemon over D-Bus (spec 04 assumes NetworkManager), its secret agent answered by the shell, VPN plugins, connectivity check, rfkill | **No:** the image runs systemd-networkd and wpa_supplicant; NetworkManager and ModemManager are in freedesktop-sdk |
| Sound | PipeWire, WirePlumber (default devices, volume, mute), pipewire-pulse | Yes |
| Battery | UPower | Yes |
| Power mode | A power-mode service and its policy (D119, D132) | **No**, and not in freedesktop-sdk |
| Per-app energy | Per-app processor and GPU time from app scopes (spec 32 section 1) | No service; to design |
| Bluetooth | BlueZ (bluetoothd, its pairing agent answered by the shell), rfkill | **No:** in freedesktop-sdk |
| Brightness | logind `SetBrightness` (ASSUMED in 261.5), `/sys/class/backlight`; DDC/CI for external displays | logind yes; DDC/CI **no**, not in freedesktop-sdk |
| Auto-brightness | iio-sensor-proxy | Yes |
| Night light schedule, automatic time zone, location | geoclue | **No:** library only; the service is in freedesktop-sdk |
| Input methods | fcitx5 or IBus's daemon | **No**, and not in freedesktop-sdk |
| Clock | timedated, timesyncd | In systemd; enabled state not checked |
| Capture indicator | The capture monitor (spec 32 section 4) | Designed, not built |
| Background apps | The session service of spec 32 section 3.1; the status-icon registry | Designed, not built |
| Agents | envd and the agent manager (spec 05) | Parked |
| Account and power | logind (suspend, reboot, power off, lock, inhibitors), the account service (spec 26) | logind yes; spec 26 in progress |
| Updates | bootc's staged image; fwupd | Yes |
| Backup | The backup service (spec 20) | Not built |

## 8. Not checked

- macOS's current menus are described from Apple's guidelines and user guide pages read on 2026-12-18 and from general knowledge of macOS; menus at macOS 26 exactly (the Low Power Mode control, the Sound item's default) were not checked on a Mac. Windows 11 and GNOME are described from general knowledge, except GNOME's background apps section (release notes of GNOME 44 and a later bug report).
- That logind's `SetBrightness` is in systemd 261.5; that timesyncd is enabled in the image.
- Which VPN plugins exist as elements.
- Every value proposed here (icons, colors, order, names of rows) is ours, to judge in the canvas.

Sources read: Apple Human Interface Guidelines, "The menu bar" (developer.apple.com/design/human-interface-guidelines/the-menu-bar); Apple Mac User Guide, Control Center (support.apple.com/guide/mac-help/mchl50f94f8f); GNOME 44 release coverage of "Background Apps".
